use super::message::MessageId;
use super::session::{SessionState, Unsaved};
use super::steering::InFlight;
use super::{Outcome, Thread};

const NOTICE: &str = "<fork>\nThe conversation was forked here. Everything above happened in the original thread, before the fork; everything from here on happens only in this new thread, and neither thread sees what the other does next. The original goes on with its own work, so do not continue that work here. Only answer the message that follows.\n</fork>";

#[derive(Default)]
pub struct Fork {
    origin: Option<SessionState>,
    owes_notice: bool,
    told_by: Option<MessageId>,
}

impl Thread {
    pub fn forked(&self, note: String) -> Unsaved {
        let in_flight = || self.sent.iter().chain(&self.steering.steered);
        let uuids = |is_taken: bool| -> Vec<&str> {
            let sent = in_flight().filter(|sent| sent.is_taken == is_taken);
            sent.map(|sent| sent.outgoing.uuid.as_str()).collect()
        };
        let (taken, unread) = (uuids(true), uuids(false));
        let session = self.kept_session();
        let session = session.filter(|session| session.is_used() && !session.id.is_empty());
        let session = session.map(|session| {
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

    pub(super) fn fork_opened(&mut self, origin: Option<SessionState>) {
        self.fork = Fork {
            owes_notice: origin.is_some(),
            origin,
            told_by: None,
        };
    }

    pub(super) fn back_to_origin(&mut self) {
        if let Some(origin) = self.fork.origin.take() {
            self.session = Some(origin);
        }
    }

    pub(super) fn forget_fork(&mut self) {
        self.fork = Fork::default();
    }

    pub fn fork_notice(&self) -> Option<&'static str> {
        self.fork.owes_notice.then_some(NOTICE)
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
