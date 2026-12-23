use gpui::Context;

use super::Console;
use super::form::Form;
use super::log::{self, Log};
use super::running::Outputs;
use super::save::SaveForm;
use crate::server::manual::{Heard, HeardNow, ManualState, TurnEnd};
use crate::thread::state::{Problem, State};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    NoThread,
    Starting,
    Closed,
    Opening,
    Refused,
    Gone,
    Live,
    Lost,
}

#[derive(Default)]
pub struct Desk {
    pub state: ManualState,
    pub ended: Option<TurnEnd>,
    pub answer: Option<String>,
    pub refused: Option<String>,
    pub outputs: Outputs,
    pub log: Log,
    pub form: Option<Form>,
    pub save: Option<SaveForm>,
    has_opened: bool,
}

fn running(state: &ManualState) -> usize {
    state.requests.len() + state.tools.len()
}

impl Desk {
    pub fn follow(&mut self, state: &State) -> Phase {
        match state {
            State::Closed => {
                self.has_opened = false;
                Phase::Closed
            }
            State::Loading => {
                self.has_opened = false;
                Phase::Opening
            }
            State::Idle | State::Working | State::Waiting => {
                self.has_opened = true;
                Phase::Live
            }
            State::Failed(Problem::Disconnected(_)) => Phase::Lost,
            State::Failed(Problem::Gone(_)) => Phase::Gone,
            State::Failed(_) if self.has_opened => Phase::Live,
            State::Failed(_) => Phase::Refused,
        }
    }

    pub fn start(&mut self, cx: &mut Context<Console>) {
        self.has_opened = true;
        self.forget_turn();
        let living = ManualState {
            living: true,
            ..ManualState::default()
        };
        self.replace_state(living, cx);
        self.log.note("A new session has started.");
    }

    pub fn lose_server(&mut self, cx: &mut Context<Console>) {
        self.forget_turn();
        self.replace_state(ManualState::default(), cx);
        self.log.note("The server has exited.");
    }

    pub fn hear(&mut self, now: &HeardNow, cx: &mut Context<Console>) -> bool {
        self.refused = None;
        if now.state.in_turn && !self.state.in_turn {
            self.forget_turn();
        }
        let runs_more = self.replace_state(now.state.clone(), cx);
        if let Some(what) = &now.what {
            self.take_in(what);
        }
        runs_more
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

    fn replace_state(&mut self, state: ManualState, cx: &mut Context<Console>) -> bool {
        self.outputs.follow(&state.tools, cx);
        let runs_more = state.scenario.is_none() && running(&state) > running(&self.state);
        self.state = state;
        runs_more
    }
}
