mod problem;
mod requests;
mod status;

use super::Talk;
use crate::link::standing::{Phase, Standing, Trouble};
use crate::thread::ending::line_of;
use crate::thread::state::{Problem, State};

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
    pub fn why_failed(&self) -> Option<String> {
        let told = |trouble: Trouble| {
            let pieces = trouble.title.iter();
            line_of(&pieces.map(|piece| piece.text.as_str()).collect::<String>())
        };
        if let Some(error) = self.unreadable() {
            return Some(told(problem::unreadable(error)));
        }
        let State::Failed(problem) = self.thread.state() else {
            return None;
        };
        let said = match problem {
            Problem::Agent(failure) => line_of(&failure.message),
            _ => String::new(),
        };
        if !said.is_empty() {
            return Some(said);
        }
        let agent = self.thread.agent();
        Some(told(problem::trouble(problem, agent, self.harness())))
    }

    pub fn permission_asked(&self) -> Option<String> {
        requests::permission_asked(&self.thread)
    }

    pub fn question_asked(&self) -> Option<String> {
        requests::question_asked(&self.thread)
    }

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
