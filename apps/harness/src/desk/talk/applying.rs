use std::sync::Arc;
use std::time::SystemTime;

use super::{Talk, Told};
use crate::harness::level::Level;
use crate::server::command::Command;
use crate::server::event::{Event, Usage};
use crate::store::record::{NotesSeen, Record};
use crate::store::standing::Briefing;
use crate::thread::ending::Turned;
use crate::thread::state::{Problem, State};
use crate::thread::sub_agents::SubAgent;
use crate::thread::{Outcome, Thread};

#[derive(PartialEq, Eq)]
pub struct Announced {
    state: State,
    is_busy: bool,
    has_permission: bool,
    has_question: bool,
    usage: Option<Usage>,
    sub_agents: Arc<[SubAgent]>,
    notes_seen: Option<NotesSeen>,
    briefing: Arc<Briefing>,
    mode_due: Option<Level>,
    turned: Turned,
}

impl Announced {
    pub fn starting_with(record: &Record) -> Self {
        Self {
            notes_seen: record.notes_seen,
            briefing: record.briefing.clone(),
            mode_due: record.mode_due,
            state: State::Closed,
            is_busy: false,
            has_permission: false,
            has_question: false,
            usage: None,
            sub_agents: Arc::default(),
            turned: Turned::default(),
        }
    }

    fn has_newly_failed(&self, before: &Self) -> bool {
        let State::Failed(problem) = &self.state else {
            return false;
        };
        let has_lost_agent =
            before.state == State::Idle && !matches!(problem, Problem::Disconnected(_));
        let is_new = !matches!(before.state, State::Failed(_));
        is_new && (before.is_busy || has_lost_agent)
    }
}

impl From<&Thread> for Announced {
    fn from(thread: &Thread) -> Self {
        Self {
            state: thread.state().clone(),
            is_busy: thread.is_busy(),
            has_permission: !thread.permissions().is_empty(),
            has_question: !thread.questions().is_empty(),
            usage: thread.usage(),
            sub_agents: thread.sub_agents().clone(),
            notes_seen: thread.notes_seen(),
            briefing: thread.briefing().clone(),
            mode_due: thread.mode_due(),
            turned: thread.turned().clone(),
        }
    }
}

impl Talk {
    pub fn apply(&mut self, event: Event) {
        if !self.awaited.takes(&event) {
            return;
        }
        let waiting = self.count_waiting();
        let was_preparing = self.thread.preparing().is_some();
        let was_closing = self.thread.is_closing();
        let requests = self.thread.open_requests();
        let is_own = self.thread.is_compacting_at_rest();
        let was_busy = self.thread.is_busy();
        let mut outcomes = self.thread.apply(event);
        if is_own {
            outcomes = self.thread.compacted_at_rest(outcomes);
        } else if was_busy && !self.thread.is_busy() {
            self.thread.rests_since(SystemTime::now());
        }
        let has_closed = was_closing && !self.thread.is_closing();
        if has_closed {
            self.begin();
        }
        if waiting != self.count_waiting() {
            self.tell(Told::UnsentChanged);
        }
        if self.thread.open_requests() > requests {
            self.tell(Told::Stirred);
        }
        for outcome in outcomes {
            self.follow(outcome);
        }
        if has_closed {
            self.save();
        }
        if was_preparing && !self.thread.is_held() {
            self.stop_small();
        }
        if let Some(sent) = self.thread.release() {
            self.go(sent);
        }
        self.keep_offer();
        self.send_waiting();
        self.go_on_by_hand();
    }

    fn count_waiting(&self) -> (usize, usize) {
        let queued = self.thread.queue().messages().count();
        (self.thread.unsettled().count(), queued)
    }

    fn follow(&mut self, outcome: Outcome) {
        match outcome {
            Outcome::GiveBack(message) => self.give_back(message),
            Outcome::GiveBackTaken(message) => {
                self.thread.queue_mut().put_first_taken(message);
                self.tell(Told::UnsentChanged);
            }
            Outcome::TurnEnded => self.tell(Told::TurnEnded),
            Outcome::Titled(title) => self.tell(Told::Titled(title)),
            Outcome::SessionChanged(session) => self.tell(Told::SessionChanged(session)),
            Outcome::OptionPicked { option: id, value } => {
                self.tell(Told::OptionPicked { id, value });
            }
            Outcome::OptionsChanged => {
                let picked = self.thread.picked().clone();
                self.tell(Told::OptionsChanged(picked));
            }
            Outcome::OpenAnew => self.open_anew(),
            Outcome::LookUp { lookup, what } => self.look_up(lookup, what),
            Outcome::HarnessCall { call, what } => self.tell(Told::HarnessCall { call, what }),
            Outcome::Restore { option, value } => self.command(Command::SetOption {
                thread: self.thread.id,
                option,
                value,
            }),
        }
    }

    pub fn announce(&mut self) {
        let now = Announced::from(&self.thread);
        if self.announced.notes_seen != now.notes_seen {
            self.tell(Told::NotesSeen(now.notes_seen));
        }
        if self.announced.briefing != now.briefing {
            self.tell(Told::Briefed(now.briefing.clone()));
        }
        if self.announced.mode_due != now.mode_due {
            self.tell(Told::ModeDue(now.mode_due));
        }
        if self.announced.turned != now.turned {
            self.tell(Told::Turned(now.turned.course.clone()));
        }
        if now.has_newly_failed(&self.announced) {
            self.tell(Told::Stirred);
        }
        if self.announced != now {
            self.announced = now;
            self.save();
        }
        self.save_soon();
    }
}
