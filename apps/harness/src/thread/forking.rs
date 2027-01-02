use super::cited_message;
use super::context::task::ABOUT_REPORT;
use super::message::MessageId;
use super::session::{SessionState, Unsaved};
use super::steering::InFlight;
use super::{Outcome, Thread};

const QUESTION: &str = "The conversation was forked here. Everything above happened in the original thread, before the fork; everything from here on happens only in this new thread, and neither thread sees what the other does next. The original goes on with its own work, so do not continue that work here. Only answer the message that follows.";
const DIRECTION: &str = "This is a new task in Harness, forked here from another thread. Everything above happened in the original thread, before the fork; everything from here on happens only in this new thread, and neither thread sees what the other does next. The original goes on with its own work, so do not continue that work here, and leave a question that is open above to it. The message that follows is from the user and gives this task its own direction. The user follows this thread on a board, and reads and answers here, so ask here whatever you need to know. Investigate first: find out what is asked and propose what to do. Change a file only when the message that follows clearly asks for it, or after the user has agreed in this thread; what the user agreed to above counts for the original only.";
const OWN_REPORT: &str =
    "This thread is a task of its own, so report now speaks for it and no longer for the original.";

#[derive(Default)]
pub struct Fork {
    origin: Option<SessionState>,
    owes_notice: bool,
    told_by: Option<MessageId>,
    is_task: bool,
}

impl Thread {
    pub fn forked(&self, note: String) -> Unsaved {
        let in_flight = || self.sent.iter().chain(&self.steering.steered);
        let uuids = |is_taken: bool| -> Vec<&str> {
            let sent = in_flight().filter(|sent| sent.is_taken == is_taken);
            sent.map(|sent| sent.outgoing.uuid.as_str()).collect()
        };
        let (taken, unread) = (uuids(true), uuids(false));
        let session = self.used_session().map(|session| {
            let mut session = session.clone();
            session.is_to_fork = true;
            session.promised.clear();
            session.sent.retain(|uuid| !unread.contains(&&**uuid));
            session
        });
        let sessions = session.map(|session| (self.harness.to_string(), session));
        Unsaved {
            collected: self.transcript.copied(note, &taken),
            sessions: sessions.into_iter().collect(),
            topics: self.topics.copied(),
            pins: None,
            sub_agents: self.sub_agents.copied(),
        }
    }

    pub(super) fn kept_session(&self) -> Option<&SessionState> {
        self.fork.origin.as_ref().or(self.session.as_ref())
    }

    fn used_session(&self) -> Option<&SessionState> {
        let session = self.kept_session();
        session.filter(|session| session.is_used() && !session.id.is_empty())
    }

    pub fn can_be_copied(&self) -> bool {
        self.used_session().is_some()
    }

    pub(super) fn fork_opened(&mut self, origin: Option<SessionState>) {
        self.fork = Fork {
            owes_notice: origin.is_some(),
            origin,
            told_by: None,
            is_task: self.fork.is_task,
        };
    }

    pub(super) fn back_to_origin(&mut self) {
        if let Some(origin) = self.fork.origin.take() {
            self.session = Some(origin);
        }
    }

    pub(super) fn forget_fork(&mut self) {
        self.fork = Fork {
            is_task: self.fork.is_task,
            ..Fork::default()
        };
    }

    pub fn heed_task(&mut self, is_task: bool) {
        self.fork.is_task = is_task;
    }

    pub fn owes_fork_notice(&self) -> bool {
        self.fork.owes_notice
    }

    pub fn fork_notice(&self, first: &str) -> Option<String> {
        if !self.fork.owes_notice {
            return None;
        }
        let is_question = cited_message::parse(first).is_some();
        let told = match (self.fork.is_task, is_question) {
            (false, _) => QUESTION.to_string(),
            (true, true) => format!("{QUESTION} {OWN_REPORT} {ABOUT_REPORT}"),
            (true, false) => format!("{DIRECTION} {OWN_REPORT} {ABOUT_REPORT}"),
        };
        Some(format!("<fork>\n{told}\n</fork>"))
    }

    pub(super) fn fork_taken(&mut self, id: MessageId) -> Option<Outcome> {
        if std::mem::take(&mut self.fork.owes_notice) {
            self.fork.told_by = Some(id);
        }
        self.fork.origin.take()?;
        let session = self.session.as_ref()?;
        Some(Outcome::SessionChanged(session.id.clone()))
    }

    pub(super) fn fork_refused(&mut self, sent: &InFlight) {
        if self
            .fork
            .told_by
            .take_if(|id| *id == sent.outgoing.id)
            .is_some()
        {
            self.fork.owes_notice = true;
        }
    }
}
