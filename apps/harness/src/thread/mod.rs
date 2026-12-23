pub mod citation;
pub mod cited_message;
mod incoming;
pub mod mention;
pub mod message;
pub mod opening;
pub mod options;
pub mod permission;
pub mod question;
pub mod queue;
pub mod requests;
pub mod session;
pub mod state;
mod steering;
#[cfg(test)]
mod tests;
pub mod tool_call;
pub mod transcript;
pub mod unsent;

use serde::{Deserialize, Serialize};

use crate::server::event::{AgentCommand, OptionValue};
use message::{Message, Picture};
use opening::offer::Offer;
use opening::{Picked, Restoring};
use options::Options;
use permission::Asked;
use question::Asking;
use queue::Queue;
use requests::{Answered, Open};
use session::SessionState;
use state::State;
use steering::{InFlight, Steering};
use transcript::Transcript;

pub const UNKNOWN_AGENT: &str = "the agent";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ThreadId(pub u64);

pub enum Outcome {
    GiveBack(Message),
    TurnEnded,
    Titled(String),
    SessionChanged(String),
    OptionPicked { option: String, value: OptionValue },
    OptionsChanged,
    Restore { option: String, value: OptionValue },
}

pub struct Thread {
    pub id: ThreadId,
    agent: String,
    session: Option<SessionState>,
    saved_session: Option<SessionState>,
    session_ended: bool,
    is_resuming: bool,
    is_marked: bool,
    state: State,
    transcript: Transcript,
    permissions: Open<Asked>,
    questions: Open<Asking>,
    answered: Answered,
    options: Options,
    picked: Picked,
    restoring: Option<Restoring>,
    offer: Offer,
    sent: Option<InFlight>,
    steering: Steering,
    queue: Queue,
    taken_out: Vec<String>,
    stopping: bool,
    is_closing: bool,
    counted: u64,
}

impl Thread {
    pub fn new(id: ThreadId) -> Self {
        Self {
            id,
            agent: UNKNOWN_AGENT.to_string(),
            session: None,
            saved_session: None,
            session_ended: false,
            is_resuming: false,
            is_marked: false,
            state: State::Closed,
            transcript: Transcript::default(),
            permissions: Open::default(),
            questions: Open::default(),
            answered: Answered::default(),
            options: Options::default(),
            picked: Picked::default(),
            restoring: None,
            offer: Offer::default(),
            sent: None,
            steering: Steering::default(),
            queue: Queue::default(),
            taken_out: Vec::new(),
            stopping: false,
            is_closing: false,
            counted: 0,
        }
    }

    pub fn address(&mut self, agent: &str) {
        self.agent = agent.to_string();
    }

    pub fn agent(&self) -> &str {
        &self.agent
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn transcript(&self) -> &Transcript {
        &self.transcript
    }

    pub fn options(&self) -> &Options {
        &self.options
    }

    pub fn commands(&self) -> &[AgentCommand] {
        &self.offer.commands
    }

    pub fn in_turn(&self) -> bool {
        matches!(self.state, State::Working | State::Waiting)
    }

    pub fn connected(&self) -> bool {
        let loading = matches!(self.state, State::Closed | State::Loading);
        self.session.is_some() && !self.session_ended && !loading
    }

    pub fn takes_message(&self) -> bool {
        self.connected() && self.state == State::Idle
    }

    pub fn start_reading(&mut self, key: u64) -> Option<Vec<message::ImageFile>> {
        self.transcript.start_reading(key)
    }

    pub fn illustrate(&mut self, key: u64, pictures: Vec<Option<Picture>>) {
        self.transcript.illustrate(key, pictures);
    }

    pub fn stop(&mut self) -> bool {
        if !self.in_turn() {
            return false;
        }
        self.stopping = true;
        self.close_requests();
        self.state.resume();
        true
    }
}
