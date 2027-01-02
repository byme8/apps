pub mod closing;
pub mod held;
pub mod modes;
pub mod offer;
mod restore;
mod switching;

use std::collections::BTreeMap;

use super::message::{Message, MessageId};
use super::pins::Pins;
use super::session::SessionState;
use super::state::{Problem, Retry};
use super::topics::Topics;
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
        self.pins = Pins::kept(kept.pins);
        self.topics = Topics::kept(kept.topics, kept.told, transcript.last_break());
        self.transcript = transcript.takes_the_place_of(&self.transcript);
        self.sub_agents.show(kept.sub_agents);
        self.transcript.speak_for(&self.harness);
        self.saved_sessions.clone_from(&kept.sessions);
        self.others = kept.sessions;
        self.session = self.others.remove(&*self.harness);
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
            self.back_to_origin();
            self.is_resuming = self.session.as_ref().is_some_and(SessionState::is_used);
            self.session_ended = true;
            self.restoring = None;
        }
        opening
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
        let had_to_lose = self.has_to_lose();
        self.not_opened();
        self.state.fail(Problem::NotReady(reason), true);
        self.has_failed(had_to_lose);
        self.give_up_held()
    }

    pub fn close(&mut self) -> bool {
        self.end_with_agent();
        self.close_requests();
        self.not_opened();
        self.sent = None;
        self.take_back_steered();
        self.stopping = false;
        self.session_ended = true;
        self.stop_sub_agents();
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
        self.transcript.settle_aside(&read);
        self.settle_taken_back(&read);
        self.queue.leave_out_read(&read);
        let mut now = known.filter(|_| is_resuming).unwrap_or_default();
        let origin = now.is_to_fork.then(|| now.clone());
        let is_fork = std::mem::take(&mut now.is_to_fork);
        self.fork_opened(origin);
        now.settle_promises(&read);
        now.id.clone_from(&session);
        now.mark = mark.or(now.mark);
        let last = now.sent.last().filter(|last| read.contains(last));
        let has_lost_last = last.is_none() && !now.sent.is_empty();
        if let Some(position) = last.and_then(|last| self.transcript.known_up_to(last)) {
            now.seen = now.seen.max(position);
        }
        self.session = Some(now);
        self.forget_symbols_notice(has_lost_last);
        if is_new && !is_fork {
            self.knows_symbols();
            self.forget_notes();
        } else if has_lost_last {
            self.doubt_notes();
        }
        if is_new && !is_fork || has_lost_last {
            self.doubt_brief();
        }
        self.session_ended = false;
        self.works_behind = false;
        self.sub_agents.follow(Vec::new(), &self.harness);
        self.owes_context = self.is_context_due();
        let mut outcomes = Vec::new();
        if is_new && !is_fork {
            outcomes.push(Outcome::SessionChanged(session));
        }
        let is_first = !is_resuming && !self.owes_context;
        outcomes.extend(self.put_back_options(options, is_first));
        outcomes
    }

    pub(super) fn held(&self) -> Option<MessageId> {
        let held = self.sent.as_ref().filter(|sent| sent.is_held);
        held.map(|sent| sent.outgoing.id)
    }
}
