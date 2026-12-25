pub mod citation;
pub mod cited_message;
pub mod context;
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
pub mod topics;
pub mod transcript;
pub mod unsent;

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::harness::names::Names;
use crate::server::event::{AgentCommand, LookUp, OptionValue, Usage};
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
use topics::{Told, Topics};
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
    OpenAnew,
    LookUp { lookup: u64, what: LookUp },
}

pub struct Thread {
    pub id: ThreadId,
    harness: Arc<str>,
    agent: String,
    names: Arc<Names>,
    session: Option<SessionState>,
    others: BTreeMap<String, SessionState>,
    saved_sessions: BTreeMap<String, SessionState>,
    leaving: Option<Arc<str>>,
    session_ended: bool,
    is_resuming: bool,
    is_marked: bool,
    owes_context: bool,
    state: State,
    transcript: Transcript,
    topics: Topics,
    small_room: Option<usize>,
    permissions: Open<Asked>,
    questions: Open<Asking>,
    answered: Answered,
    options: Options,
    picked: Picked,
    restoring: Option<Restoring>,
    offer: Offer,
    usage: Option<Usage>,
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
            harness: Arc::default(),
            agent: UNKNOWN_AGENT.to_string(),
            names: Arc::default(),
            session: None,
            others: BTreeMap::new(),
            saved_sessions: BTreeMap::new(),
            leaving: None,
            session_ended: false,
            is_resuming: false,
            is_marked: false,
            owes_context: false,
            state: State::Closed,
            transcript: Transcript::default(),
            topics: Topics::default(),
            small_room: None,
            permissions: Open::default(),
            questions: Open::default(),
            answered: Answered::default(),
            options: Options::default(),
            picked: Picked::default(),
            restoring: None,
            offer: Offer::default(),
            usage: None,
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

    pub fn harness(&self) -> &str {
        &self.harness
    }

    pub fn know(&mut self, names: Arc<Names>) {
        self.names = names;
    }

    pub fn names(&self) -> &Arc<Names> {
        &self.names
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

    pub fn usage(&self) -> Option<Usage> {
        self.usage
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

    pub fn asked_at(&self) -> Option<u64> {
        self.transcript.turn_key().filter(|_| self.in_turn())
    }

    pub fn told_at(&self, note: u64) -> &[Told] {
        self.topics.told_at(note)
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
