use super::log::{self, Log};
use crate::server::manual::{Heard, HeardNow, ManualState, TurnEnd};
use crate::thread::state::State;

#[derive(Default)]
pub struct Played {
    pub state: ManualState,
    pub ended: Option<TurnEnd>,
    pub answer: Option<String>,
    pub refused: Option<String>,
    pub log: Log,
    pub has_opened: bool,
}

impl Played {
    pub fn follow(&mut self, state: &State) {
        match state {
            State::Closed | State::Loading => self.has_opened = false,
            State::Idle | State::Working | State::Waiting => self.has_opened = true,
            State::Failed(_) => {}
        }
    }

    pub fn start(&mut self, agent: &str) {
        self.has_opened = true;
        self.forget_turn();
        self.state = ManualState {
            living: true,
            ..ManualState::default()
        };
        self.log
            .note(format!("A new session of {agent} has started."));
    }

    pub fn lose_server(&mut self) {
        self.forget_turn();
        self.state = ManualState::default();
        self.log.note("The server has exited.");
    }

    pub fn hear(&mut self, now: HeardNow) {
        self.refused = None;
        if now.state.in_turn && !self.state.in_turn {
            self.forget_turn();
        }
        self.state = now.state;
        if let Some(what) = &now.what {
            self.take_in(what);
        }
    }

    fn take_in(&mut self, what: &Heard) {
        match what {
            Heard::Message { steered: false, .. } => self.forget_turn(),
            Heard::Answer { .. } | Heard::Reply { .. } => {
                self.answer = Some(log::line_for(what));
            }
            Heard::Ended { how } => {
                self.answer = None;
                self.ended = Some(*how);
            }
            Heard::Message { steered: true, .. } | Heard::Option { .. } | Heard::Stop {} => {}
        }
        self.log.hear(what);
    }

    fn forget_turn(&mut self) {
        self.ended = None;
        self.answer = None;
        self.refused = None;
    }
}
