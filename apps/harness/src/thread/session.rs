use super::context::promised::Promise;
use super::pins::Pin;
use super::sub_agents::KeptRun;
use super::topics::TopicsChange;
use super::transcript::notes::is_clear;
use super::transcript::saving::Collected;
use super::{Outcome, Thread};

const SENT_KEPT: usize = 32;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionState {
    pub id: String,
    pub mark: Option<String>,
    pub sent: Vec<String>,
    pub seen: u64,
    pub is_to_fork: bool,
    pub has_symbols: bool,
    pub promised: Vec<Promise>,
}

pub struct Unsaved {
    pub collected: Collected,
    pub sessions: Vec<(String, SessionState)>,
    pub topics: TopicsChange,
    pub pins: Option<Vec<Pin>>,
    pub sub_agents: Vec<KeptRun>,
}

impl SessionState {
    pub fn is_used(&self) -> bool {
        self.mark.is_some() || !self.sent.is_empty()
    }
}

impl Thread {
    pub fn resuming(&self) -> Option<&SessionState> {
        self.session.as_ref().filter(|_| self.is_resuming)
    }

    pub fn has_unsaved(&self) -> bool {
        self.transcript.has_unsaved()
            || self.unsaved_sessions().next().is_some()
            || self.topics.has_unsaved()
            || self.pins.has_unsaved()
            || self.sub_agents.has_unsaved()
    }

    fn unsaved_sessions(&self) -> impl Iterator<Item = (&str, &SessionState)> {
        let others = self.others.iter();
        let others = others.map(|(harness, session)| (harness.as_str(), session));
        let own = self
            .kept_session()
            .into_iter()
            .map(|session| (&*self.harness, session));
        let all = others.chain(own);
        all.filter(|(harness, session)| self.saved_sessions.get(*harness) != Some(session))
    }

    pub fn collect(&mut self) -> Unsaved {
        let sessions = self.unsaved_sessions();
        let sessions = sessions.map(|(harness, session)| (harness.to_string(), session.clone()));
        let sessions: Vec<_> = sessions.collect();
        self.saved_sessions.extend(sessions.iter().cloned());
        Unsaved {
            collected: self.transcript.collect(),
            sessions,
            topics: self.topics.collect(),
            pins: self.pins.collect(),
            sub_agents: self.sub_agents.collect(),
        }
    }

    pub fn session_of(&self, harness: &str) -> Option<&str> {
        let session = if *self.harness == *harness {
            self.kept_session()
        } else {
            self.others.get(harness)
        };
        let own = session.filter(|session| !session.is_to_fork);
        let id = own.map(|session| session.id.as_str());
        id.filter(|id| !id.is_empty())
    }

    pub(super) fn sends(&mut self, uuid: &str) {
        if let Some(session) = &mut self.session {
            session.sent.push(uuid.to_string());
        }
    }

    pub(super) fn marked(&mut self, mark: String) {
        let Some(session) = &mut self.session else {
            return;
        };
        session.mark = Some(mark);
        self.is_marked = true;
        if !self.in_turn() {
            self.settle_mark();
        }
    }

    pub(super) fn settle_mark(&mut self) {
        if !std::mem::take(&mut self.is_marked) || self.owes_context {
            return;
        }
        let last = self.transcript.last();
        if let Some(session) = &mut self.session {
            session.seen = last;
            let settled = session.sent.len().saturating_sub(SENT_KEPT);
            session.sent.drain(..settled);
        }
    }

    pub(super) fn move_to(&mut self, id: String) -> Option<Outcome> {
        let is_clearing = self.is_clearing();
        let session = self.session.as_mut().filter(|session| session.id != id)?;
        session.id.clone_from(&id);
        session.mark = None;
        let under_way = self.sent.as_ref().map(|sent| sent.outgoing.uuid.clone());
        session.sent = under_way.into_iter().collect();
        self.forget_fork();
        self.knows_symbols();
        self.drop_ended_promises();
        self.is_marked = false;
        self.owes_context = false;
        self.usage = None;
        self.forget_notes();
        if is_clearing {
            self.forget_instructions();
        } else {
            self.doubt_brief();
        }
        self.break_off();
        Some(Outcome::SessionChanged(id))
    }

    pub(super) fn is_clearing(&self) -> bool {
        let sent = self.sent.as_ref();
        let message = sent.map(|sent| &sent.outgoing.message);
        message.is_some_and(|message| message.from.is_none() && is_clear(&message.text))
    }

    pub(super) fn clear_unseen(&mut self) {
        let has_seen = self.session.as_ref().is_none_or(|session| session.seen > 0);
        if self.owes_context && !has_seen {
            self.owes_context = false;
            self.break_off();
        }
    }

    fn break_off(&mut self) {
        self.transcript.break_off(self.held());
        self.topics.forget();
        self.others.clear();
        self.saved_sessions
            .retain(|harness, _| **harness == *self.harness);
        let last_break = self.transcript.last_break();
        if let Some(session) = &mut self.session {
            session.seen = last_break;
        }
    }

    pub(super) fn forget_session(&mut self) {
        self.session = self.session.take().map(|_| SessionState::default());
        self.forget_fork();
        self.forget_symbols_notice(false);
        self.session_ended = true;
        self.is_marked = false;
        self.usage = None;
    }
}
