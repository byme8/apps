pub mod closing;
pub mod held;
pub mod offer;
mod restore;

use std::collections::BTreeMap;

use super::message::{Message, MessageId};
use super::session::SessionState;
use super::state::{Problem, Retry};
use super::transcript::Transcript;
use super::transcript::kept::Kept;
use super::{Outcome, Thread};
use crate::harness::NotReady;
use crate::server::event::{Opened, OptionValue};
pub use restore::Restoring;

pub type Picked = BTreeMap<String, OptionValue>;

impl Thread {
    pub fn show(&mut self, kept: Kept) -> Vec<Message> {
        let (transcript, undelivered) = Transcript::kept(kept.last, kept.entries);
        self.transcript = transcript;
        self.saved_session.clone_from(&kept.session);
        self.session = kept.session;
        let mut steered = undelivered.steered;
        steered.retain(|(uuid, _)| !self.taken_out.contains(uuid));
        for uuid in std::mem::take(&mut self.taken_out) {
            self.transcript.withdraw_aside(&uuid);
        }
        self.queue.recover(steered);
        if let Some(offer) = kept.offer {
            self.expect(offer);
        }
        undelivered.waiting
    }

    pub fn wants(&mut self, picked: Picked) {
        self.picked = picked;
    }

    pub fn picked(&self) -> &Picked {
        &self.picked
    }

    pub fn opening(&mut self) -> bool {
        let opening = self.state.opening();
        if opening {
            self.is_resuming = self.session.as_ref().is_some_and(SessionState::is_used);
            self.session_ended = true;
            self.restoring = None;
        }
        opening
    }

    pub fn open_anew(&mut self) -> bool {
        self.session = None;
        self.opening()
    }

    pub fn retry(&mut self) -> Option<Retry> {
        let session_lives = self.session.is_some() && !self.session_ended;
        let retry = self.state.retry(session_lives)?;
        match retry {
            Retry::GoOn => self.state.go_on(),
            Retry::Connect | Retry::Open => {
                self.opening();
            }
        }
        Some(retry)
    }

    pub fn not_ready(&mut self, reason: NotReady) -> Option<Message> {
        self.not_opened();
        self.state.fail(Problem::NotReady(reason), true);
        self.give_up_held()
    }

    pub fn close(&mut self) -> bool {
        self.close_requests();
        self.not_opened();
        self.sent = None;
        self.take_back_steered();
        self.stopping = false;
        self.session_ended = true;
        self.sleep();
        self.state.close()
    }

    pub(super) fn not_opened(&mut self) {
        self.is_resuming = false;
        self.restoring = None;
    }

    pub(super) fn opened(&mut self, opened: Opened) -> Vec<Outcome> {
        let Opened {
            session,
            options,
            mark,
            read,
        } = opened;
        let is_resuming = std::mem::take(&mut self.is_resuming);
        let known = self.session.take();
        let is_new = known.as_ref().is_none_or(|known| known.id != session);
        if !is_resuming {
            self.note_forgotten();
        }
        self.transcript.settle_aside(&read);
        self.queue.leave_out_read(&read);
        let mut now = known.filter(|_| is_resuming).unwrap_or_default();
        now.id.clone_from(&session);
        now.mark = mark.or(now.mark);
        if now.sent.last().is_some_and(|last| read.contains(last)) {
            now.seen = self.transcript.last();
        }
        self.session = Some(now);
        self.session_ended = false;
        let mut outcomes = Vec::new();
        if is_new {
            outcomes.push(Outcome::SessionChanged(session));
        }
        outcomes.extend(self.put_back_options(options));
        outcomes
    }

    fn held(&self) -> Option<MessageId> {
        let held = self.sent.as_ref().filter(|sent| sent.is_held);
        held.map(|sent| sent.outgoing.id)
    }

    pub(super) fn note_forgotten(&mut self) {
        let held = self.held();
        if self.transcript.has_nothing_but(held) {
            return;
        }
        let note = format!(
            "{} started a new conversation here and does not remember the messages above.",
            self.agent
        );
        self.transcript.note_before(held, note);
    }
}
