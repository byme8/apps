mod problem;
mod requests;
mod status;

use super::Talk;
use crate::link::standing::{Phase, Standing};
use crate::thread::state::State;

fn phase(talk: &Talk) -> Phase {
    let thread = &talk.thread;
    if talk.unreadable().is_some() || matches!(thread.state(), State::Failed(_)) {
        Phase::Stopped
    } else if talk.takes_message() {
        Phase::Ready
    } else if thread.is_busy() {
        Phase::Working
    } else {
        Phase::Loading
    }
}

impl Talk {
    pub fn standing(&self) -> Standing {
        let agent = self.thread.agent();
        let unreadable = self.unreadable().map(problem::unreadable);
        let trouble = unreadable.or_else(|| match self.thread.state() {
            State::Failed(problem) => Some(problem::trouble(problem, agent, self.harness())),
            _ => None,
        });
        Standing {
            agent: agent.to_string(),
            folder: self.folder().display().to_string(),
            phase: phase(self),
            in_turn: self.thread.in_turn(),
            status: status::status(&self.thread),
            activity: status::activity(&self.thread),
            preparing: self.thread.preparing().map(|preparing| preparing.text()),
            trouble,
            requests: requests::requests(&self.thread),
        }
    }
}
