mod acting;
mod filled;
mod hints;
mod kinds;
mod log;
mod phase;
mod played;
mod said;
mod saving;
mod state;
mod whys;

use std::collections::{BTreeMap, VecDeque};

use super::{Desk, WindowName};
use crate::link::beside::console::ScenarioRow;
use crate::link::outlet::console::Console;
use crate::server::command::Command;
use crate::server::manual::{ManualEvent, ScenarioInfo};
use crate::thread::ThreadId;
use played::Played;
use saving::Saving;

pub struct ByHand {
    has_console: bool,
    played: BTreeMap<ThreadId, Played>,
    blank: Played,
    scenarios: Vec<ScenarioInfo>,
    saving: VecDeque<Saving>,
    shown: Console,
}

fn row(info: &ScenarioInfo) -> ScenarioRow {
    ScenarioRow {
        name: info.name.clone(),
        about: info.about.clone(),
        group: info.group,
        try_this: hints::to_try(info).map(str::to_string),
    }
}

impl ByHand {
    pub fn new(has_console: bool) -> Self {
        let kinds = if has_console {
            kinds::all()
        } else {
            Vec::new()
        };
        Self {
            has_console,
            played: BTreeMap::new(),
            blank: Played::default(),
            scenarios: Vec::new(),
            saving: VecDeque::new(),
            shown: Console {
                kinds,
                ..Console::default()
            },
        }
    }

    fn played(&self, thread: Option<ThreadId>) -> &Played {
        thread
            .and_then(|thread| self.played.get(&thread))
            .unwrap_or(&self.blank)
    }

    fn played_mut(&mut self, thread: ThreadId) -> &mut Played {
        self.played.entry(thread).or_default()
    }

    fn answer(&mut self, form: u32, problem: Option<&str>) {
        let problem = problem.map(str::to_string);
        self.shown.used.push((form, problem));
    }

    fn know(&mut self, scenarios: Vec<ScenarioInfo>) {
        self.shown.scenarios = scenarios.iter().map(row).collect();
        self.scenarios = scenarios;
    }

    fn show_log(&mut self, thread: Option<ThreadId>) {
        let log = &self.played(thread).log;
        let shown = self.shown.log.last().map_or(0, |entry| entry.number);
        if self.shown.state.thread != thread.map(|thread| thread.0) || shown != log.last() {
            self.shown.log = log.all();
        }
    }
}

impl Desk {
    pub(in crate::desk) fn manual(&mut self, event: ManualEvent) {
        if !self.console.has_console {
            return;
        }
        match event {
            ManualEvent::Ready => self.command_by_hand(Command::Scenarios {}),
            ManualEvent::Started(thread) => {
                if self.talks.contains_key(&thread) {
                    let agent = self.agent_played_in(thread);
                    self.console.played_mut(thread).start(&agent);
                }
            }
            ManualEvent::Heard { thread, now } => self.console.played_mut(thread).hear(now),
            ManualEvent::Scenarios(known) => self.console.know(known),
            ManualEvent::Saved(known) => {
                self.console.know(known);
                self.saved_by_hand();
            }
            ManualEvent::SaveRefused(problem) => self.save_refused(&problem),
            ManualEvent::Refused { thread, problem } => {
                self.console.played_mut(thread).refused = Some(problem);
            }
            ManualEvent::Lost => {
                self.saves_lost();
                for played in self.console.played.values_mut() {
                    played.lose_server();
                }
            }
        }
    }

    pub(in crate::desk) fn follow_by_hand(&mut self) {
        let console = self.window(WindowName::Console);
        if console.is_none_or(|window| window.outlet.is_none()) {
            return;
        }
        let store = &self.store;
        self.console
            .played
            .retain(|thread, _| store.thread(*thread).is_some());
        let thread = self.open_in(WindowName::Main);
        self.follow_played(thread);
        let state = self.state_by_hand(thread);
        self.console.show_log(thread);
        self.console.shown.state = state;
    }

    pub(in crate::desk) fn console_shown(&self) -> &Console {
        &self.console.shown
    }

    pub(in crate::desk) fn console_told(&mut self) {
        self.console.shown.used.clear();
    }

    fn follow_played(&mut self, thread: Option<ThreadId>) {
        if let Some(thread) = thread {
            self.console.played_mut(thread);
        }
        for (thread, played) in &mut self.console.played {
            if let Some(talk) = self.talks.get(thread) {
                played.follow(talk.thread.state());
            }
        }
    }

    fn command_by_hand(&self, command: Command) {
        if let Some(connection) = &self.connection {
            connection.send(command);
        }
    }
}
