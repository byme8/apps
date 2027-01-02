pub mod citation;
pub mod cited_message;
pub mod context;
pub mod ending;
pub mod forking;
mod incoming;
pub mod mention;
pub mod message;
pub mod opening;
pub mod options;
pub mod permission;
pub mod pins;
pub mod question;
pub mod queue;
pub mod requests;
pub mod resting;
pub mod session;
pub mod sorting;
pub mod state;
mod steering;
pub mod sub_agents;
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
use crate::server::harness_call::HarnessCall;
use context::apparatus::Briefed;
use context::group_notes::Notes;
use context::promised::GoingRuns;
use context::symbols::Symbols;
use ending::Ending;
use forking::Fork;
use message::Message;
use opening::offer::Offer;
use opening::{Picked, Restoring};
use options::Options;
use permission::Asked;
use pins::Pins;
use question::Asking;
use queue::Queue;
use requests::{Answered, Open};
use resting::Rest;
use session::SessionState;
use state::State;
use steering::{InFlight, Steering};
use sub_agents::SubAgents;
use topics::{Told, Topics};
use transcript::Transcript;

pub const UNKNOWN_AGENT: &str = "the agent";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ThreadId(pub u64);

pub enum Outcome {
    GiveBack(Message),
    GiveBackTaken(Message),
    TurnEnded,
    Titled(String),
    SessionChanged(String),
    OptionPicked { option: String, value: OptionValue },
    OptionsChanged,
    Restore { option: String, value: OptionValue },
    OpenAnew,
    LookUp { lookup: u64, what: LookUp },
    HarnessCall { call: u64, what: HarnessCall },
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
    fork: Fork,
    state: State,
    ending: Ending,
    transcript: Transcript,
    topics: Topics,
    pins: Pins,
    small_room: Option<usize>,
    permissions: Open<Asked>,
    questions: Open<Asking>,
    answered: Answered,
    options: Options,
    picked: Picked,
    restoring: Option<Restoring>,
    modes: opening::modes::Modes,
    offer: Offer,
    usage: Option<Usage>,
    notes: Notes,
    briefed: Briefed,
    symbols: Symbols,
    runs: GoingRuns,
    sent: Option<InFlight>,
    steering: Steering,
    queue: Queue,
    taken_out: Vec<String>,
    stopping: bool,
    stopped_by: Option<String>,
    works_behind: bool,
    sub_agents: SubAgents,
    rest: Rest,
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
            fork: Fork::default(),
            state: State::Closed,
            ending: Ending::default(),
            transcript: Transcript::default(),
            topics: Topics::default(),
            pins: Pins::default(),
            small_room: None,
            permissions: Open::default(),
            questions: Open::default(),
            answered: Answered::default(),
            options: Options::default(),
            picked: Picked::default(),
            restoring: None,
            modes: opening::modes::Modes::default(),
            offer: Offer::default(),
            usage: None,
            notes: Notes::default(),
            briefed: Briefed::default(),
            symbols: Symbols::default(),
            runs: GoingRuns::default(),
            sent: None,
            steering: Steering::default(),
            queue: Queue::default(),
            taken_out: Vec::new(),
            stopping: false,
            stopped_by: None,
            works_behind: false,
            sub_agents: SubAgents::default(),
            rest: Rest::None,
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

    pub fn works_behind(&self) -> bool {
        self.works_behind && !self.session_ended
    }

    pub fn is_stopping(&self) -> bool {
        self.stopping
    }
}
