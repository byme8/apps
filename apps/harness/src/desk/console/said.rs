use super::log::ending;
use super::phase::Phase;
use super::whys::Stand;
use crate::server::ServerState;
use crate::server::manual::TurnEnd;

const START: &str = "Send a message in Harness, or play a scenario.";
const PRESS_RETRY: &str = "Press Retry in Harness to go on.";

#[derive(Debug, PartialEq, Eq)]
pub struct Said {
    pub line: String,
    pub next: String,
}

impl Said {
    fn new(line: impl Into<String>, next: impl Into<String>) -> Self {
        Self {
            line: line.into(),
            next: next.into(),
        }
    }
}

impl Stand<'_> {
    pub fn said(&self) -> Said {
        let state = &self.played.state;
        match self.phase {
            Phase::NoThread => return Said::new("Open a thread to play its agent.", ""),
            Phase::Lost => return Said::new("The server has exited. Press Retry in Harness.", ""),
            Phase::Starting => return Said::new("Harness is starting.", ""),
            Phase::Closed => return Said::new("No session is running.", "Playing starts one."),
            Phase::Opening => return Said::new("Harness is opening this thread.", ""),
            Phase::Refused => return self.said_without_session(),
            Phase::Live if !state.living => {
                return Said::new("The session has crashed. Press Retry in Harness.", "");
            }
            Phase::Live => {}
        }
        if let Some(name) = &state.scenario {
            return self.said_while_playing(name);
        }
        if let Some(asked) = self.asked() {
            let next = "Answer in Harness, or press Take back under Running.";
            return Said::new(asked, next);
        }
        if state.in_turn {
            let next = "Use the buttons, or reply below. End turn hands over to Harness.";
            return Said::new("Your turn: you are the agent.", next);
        }
        self.said_between_turns()
    }

    pub fn hint(&self) -> String {
        match self.why_not_act() {
            Some(why) => format!("{why}."),
            None if self.played.state.in_turn => {
                "Enter streams the reply, Shift+Enter starts a new line".to_string()
            }
            None => "No message is waiting: what you do shows up as background work".to_string(),
        }
    }

    fn said_without_session(&self) -> Said {
        match self.server {
            ServerState::RuntimeMissing => Said::new(
                "Harness cannot start its server.",
                "Harness says what is missing.",
            ),
            ServerState::Starting | ServerState::Running | ServerState::Failed(_) => Said::new(
                "The session did not start.",
                "Harness says why. Press Retry there.",
            ),
        }
    }

    fn said_while_playing(&self, name: &str) -> Said {
        if self.played.state.paused {
            let next = "Press Next step, Continue or Take over under Scenarios.";
            return Said::new(format!("Paused in {name}."), next);
        }
        let next = self.asked().unwrap_or_default();
        Said::new(format!("Playing {name}\u{2026}"), next)
    }

    fn said_between_turns(&self) -> Said {
        let Some(how) = self.played.ended else {
            return Said::new(START, "");
        };
        let failed = matches!(how, TurnEnd::SignIn | TurnEnd::Failed);
        if failed && !self.takes_message {
            return Said::new(ending(how), PRESS_RETRY);
        }
        Said::new(ending(how), START)
    }

    fn asked(&self) -> Option<String> {
        let requests = &self.played.state.requests;
        let request = requests.first()?;
        Some(match requests.len() - 1 {
            0 => format!("Harness was asked: {}", request.asked),
            more => format!("Harness was asked: {} And {more} more.", request.asked),
        })
    }
}
