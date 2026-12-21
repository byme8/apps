pub mod citation;
pub mod cited_message;
mod incoming;
pub mod options;
pub mod permission;
pub mod question;
pub mod requests;
pub mod state;
pub mod tool_call;
pub mod transcript;

use serde::{Deserialize, Serialize};

use crate::harness::NotReady;
use crate::server::event::OptionValue;
use citation::Draft;
use options::Options;
use permission::Asked;
use question::Asking;
use requests::{Answered, Open};
use state::{Problem, Retry, State};
use transcript::Transcript;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ThreadId(pub u64);

pub struct Thread {
    pub id: ThreadId,
    session: Option<String>,
    session_ended: bool,
    state: State,
    transcript: Transcript,
    permissions: Open<Asked>,
    questions: Open<Asking>,
    answered: Answered,
    options: Options,
    pub draft: Draft,
    sent: Option<String>,
    stopping: bool,
}

impl Thread {
    pub fn new(id: ThreadId) -> Self {
        Self {
            id,
            session: None,
            session_ended: false,
            state: State::Starting,
            transcript: Transcript::default(),
            permissions: Open::default(),
            questions: Open::default(),
            answered: Answered::default(),
            options: Options::default(),
            draft: Draft::default(),
            sent: None,
            stopping: false,
        }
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

    pub fn in_turn(&self) -> bool {
        matches!(self.state, State::Working | State::Waiting)
    }

    pub fn connected(&self) -> bool {
        self.session.is_some() && !self.session_ended && self.state != State::Starting
    }

    pub fn send(&mut self, text: &str) -> bool {
        if text.trim().is_empty() || !self.connected() || !self.state.send() {
            return false;
        }
        if self.has_requests() {
            self.state.wait();
        }
        self.stopping = false;
        self.options.forget_problem();
        self.sent = Some(text.to_string());
        self.transcript.say(text);
        true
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

    pub fn set_option(&mut self, id: &str, value: &OptionValue) -> bool {
        self.connected() && self.options.choose(id, value)
    }

    pub fn not_ready(&mut self, reason: NotReady) {
        self.state.fail(Problem::NotReady(reason), true);
    }

    pub fn retry(&mut self, agent: &str) -> Option<Retry> {
        let resumes = self.session.is_some() && !self.session_ended;
        let retry = self.state.retry(resumes)?;
        if retry != Retry::Resume && self.session.take().is_some() {
            self.transcript.note(format!(
                "A new conversation starts here. {agent} does not remember the messages above."
            ));
        }
        Some(retry)
    }
}
