use std::collections::BTreeMap;
use std::time::Duration;

use super::Desk;
use super::timers::Purpose;
use crate::harness::Harness;
use crate::limits::{Known, LimitWindow, Limits, LimitsProblem, Reading, now};
use crate::link::limits::{AgentLimits, AllLimits, LimitsReading, ServerNow};
use crate::server::ServerState;
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::server::event::{Event, Update};
use crate::thread::ThreadId;

const LONGEST_WAIT: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct Checks {
    pub(super) known: BTreeMap<String, Known>,
    is_asked: bool,
}

fn reading(reading: &Reading) -> LimitsReading {
    let (plan, windows) = match &reading.limits {
        Limits::Windows { plan, windows } => (plan.clone(), Some(windows.clone())),
        Limits::None => (None, None),
    };
    LimitsReading {
        at: reading.at,
        plan,
        windows,
    }
}

fn ask(connection: &Connection, harness: &str, known: &mut Known, now: u64) {
    known.begins(now);
    connection.send(Command::Limits {
        harness: harness.to_string(),
    });
}

impl Checks {
    fn shown(&self, harness: &Harness) -> AgentLimits {
        let known = self.known.get(&harness.id);
        AgentLimits {
            id: harness.id.clone(),
            name: harness.name.clone(),
            colour: harness.colour.clone(),
            icon: harness.icon.clone(),
            is_checking: known.is_some_and(|known| known.is_checking),
            problem: known.and_then(|known| known.problem),
            reading: known.and_then(|known| known.reading.as_ref()).map(reading),
        }
    }
}

impl Desk {
    pub(super) fn check_limits(&mut self, is_asked: bool) {
        match self.server {
            ServerState::Running => self.ask_limits(is_asked),
            ServerState::Starting => self.checks.is_asked |= is_asked,
            ServerState::Failed(_) | ServerState::RuntimeMissing if is_asked => {
                self.checks.is_asked = true;
                self.check_again();
            }
            ServerState::Failed(_) | ServerState::RuntimeMissing => {}
        }
    }

    fn ask_limits(&mut self, is_asked: bool) {
        let Some(connection) = &self.connection else {
            return;
        };
        let now = now();
        for harness in self.harnesses.iter().filter(|harness| harness.is_ready()) {
            let known = self.checks.known.entry(harness.id.clone()).or_default();
            if !known.is_checking && (is_asked || known.is_due(now)) {
                ask(connection, &harness.id, known, now);
            }
        }
        self.mind_limits();
    }

    pub(super) fn mind_limits(&mut self) {
        self.timers.clear(Purpose::Limits);
        let is_running = self.server == ServerState::Running;
        let Some(connection) = self.connection.as_ref().filter(|_| is_running) else {
            return;
        };
        let now = now();
        let mut next: Option<u64> = None;
        for harness in self.harnesses.iter().filter(|harness| harness.is_ready()) {
            let Some(known) = self.checks.known.get_mut(&harness.id) else {
                continue;
            };
            if known.wants_check(now) {
                ask(connection, &harness.id, known, now);
            }
            next = next.into_iter().chain(known.looks_again_in(now)).min();
        }
        if let Some(next) = next {
            let after = Duration::from_millis(next).min(LONGEST_WAIT);
            self.timers.set(Purpose::Limits, after);
        }
    }

    pub(super) fn check_limits_of_offered(&mut self) {
        let is_asked = std::mem::take(&mut self.checks.is_asked);
        self.check_limits(is_asked);
    }

    pub(super) fn limits_told(&mut self, harness: String, told: Result<Limits, LimitsProblem>) {
        self.checks
            .known
            .entry(harness)
            .or_default()
            .ends(told, now());
        self.mind_limits();
    }

    fn limits_of_thread(&mut self, thread: ThreadId) -> Option<&mut Known> {
        let agent = self.talks.get(&thread)?.thread.heard_agent().to_string();
        Some(self.checks.known.entry(agent).or_default())
    }

    pub(super) fn limits_changed(&mut self, thread: ThreadId, windows: Vec<LimitWindow>) {
        if let Some(known) = self.limits_of_thread(thread) {
            known.hears(windows, now());
        }
        self.mind_limits();
    }

    fn ends_turn(&self, thread: ThreadId, update: &Update) -> bool {
        let Some(talk) = self.talks.get(&thread) else {
            return false;
        };
        let in_turn = talk.thread.in_turn();
        match update {
            Update::TurnEnded { continues, .. } => !(*continues && in_turn),
            Update::Failed { .. } => in_turn,
            Update::Background { working: false } => talk.thread.works_behind() && !in_turn,
            _ => false,
        }
    }

    pub(super) fn limits_after(&mut self, thread: ThreadId, event: &Event) {
        match event {
            Event::Opened { .. } => {
                let known = self.limits_of_thread(thread);
                let signed_out = known.filter(|it| it.problem == Some(LimitsProblem::SignIn));
                signed_out.into_iter().for_each(Known::owes_at_once);
            }
            Event::Update { update, .. } if self.ends_turn(thread, update) => {
                self.limits_owed(thread);
            }
            _ => return,
        }
        self.mind_limits();
    }

    fn limits_owed(&mut self, thread: ThreadId) {
        self.limits_of_thread(thread)
            .into_iter()
            .for_each(Known::owes);
    }

    pub(super) fn limits_of_removed(&mut self, thread: ThreadId) {
        let talk = self.talks.get(&thread);
        if talk.is_some_and(|talk| talk.thread.in_turn()) {
            self.limits_owed(thread);
            self.mind_limits();
        }
    }

    pub(super) fn limits_cut_off(&mut self) {
        self.checks.is_asked = false;
        let talks = self.talks.iter();
        let in_turn = talks.filter(|(_, talk)| talk.thread.in_turn());
        let in_turn: Vec<ThreadId> = in_turn.map(|(thread, _)| *thread).collect();
        for thread in in_turn {
            self.limits_owed(thread);
        }
        for known in self.checks.known.values_mut() {
            known.is_cut_off();
        }
        self.mind_limits();
    }

    pub(super) fn limits_shown(&self) -> AllLimits {
        let ready = self.harnesses.iter().filter(|harness| harness.is_ready());
        AllLimits {
            server: match self.server {
                ServerState::Starting => ServerNow::Starting,
                ServerState::Running => ServerNow::Running,
                ServerState::Failed(_) | ServerState::RuntimeMissing => ServerNow::Stopped,
            },
            agents: ready.map(|harness| self.checks.shown(harness)).collect(),
        }
    }
}
