use super::{BY_USER, cut, stopped_by};
use crate::server::event::StopReason;
use crate::thread::message::MessageId;
use crate::thread::{Outcome, Thread};

impl Thread {
    pub(in crate::thread) fn end_turn(
        &mut self,
        reason: StopReason,
        unread: &[MessageId],
        continues: bool,
    ) -> Option<Outcome> {
        if continues && self.in_turn() {
            self.go_on_with(unread);
            return None;
        }
        self.state.turn_ended().then(|| {
            if reason == StopReason::Cancelled {
                self.close_requests();
            }
            let by = self.stopped_by.take().filter(|_| self.stopping);
            let holds = if by.is_some() {
                self.steering.steered.iter().any(|sent| !sent.is_taken)
            } else {
                self.stopping || reason != StopReason::EndTurn
            };
            if reason == StopReason::Refusal {
                self.steered_notes_unread();
            }
            self.settle_steered(unread, holds);
            let was_stopping = std::mem::take(&mut self.stopping);
            let has_cleared = reason == StopReason::EndTurn && self.is_clearing();
            let sent = self.sent.take();
            self.brief_ended(reason, sent.as_ref());
            if let Some(sent) = &sent {
                self.transcript.deliver(sent.outgoing.id);
                if reason == StopReason::Refusal {
                    self.notices_refused(sent);
                    self.notes_unread(sent.notes.as_ref());
                }
            }
            let has_context = sent.is_some_and(|sent| sent.carried.is_some());
            self.owes_context |= has_context && reason == StopReason::Refusal;
            let by = by.filter(|_| reason == StopReason::Cancelled);
            let words = by.as_deref().map(stopped_by);
            match &words {
                Some(words) => self.transcript.note(words.as_str()),
                None => self.transcript.end_turn(reason),
            }
            let by_user = was_stopping.then(|| BY_USER.to_string());
            self.turn_over(reason, words.map(|words| cut(&words)).or(by_user));
            if has_cleared {
                self.cleared();
                self.clear_unseen();
            }
            self.settle_mark();
            Outcome::TurnEnded
        })
    }
}
