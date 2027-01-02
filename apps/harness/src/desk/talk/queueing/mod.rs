mod fate;
pub mod parked;
mod shown;
mod starting;

use super::{Talk, Told};
use crate::link::compose::message_box::BoxAct;
use crate::thread::message::Message;
pub use fate::{Fate, Stopped};

impl Talk {
    pub(super) fn queue_act(&mut self, act: BoxAct) {
        let first = self.first_waiting();
        let was_edited = self.edits_prompt();
        match act {
            BoxAct::Edit { key } => self.open_edit(key),
            BoxAct::TypeEdit { key, text } => {
                if self.is_edited(key) {
                    self.thread.queue_mut().type_edit(&text);
                    self.unsent_changed();
                }
                return;
            }
            BoxAct::KeepEdit { key, text } => {
                self.open_edit(key);
                if self.is_edited(key) {
                    self.thread.keep_queued(&text);
                }
            }
            BoxAct::RestoreEdit { key } => {
                if self.is_edited(key)
                    && let Some(read) = self.thread.queue_mut().restore()
                {
                    self.discard(read.images);
                }
            }
            BoxAct::SteerNow { key } => {
                let at = self.thread.queue().at_key(key);
                if at.is_some_and(|at| !self.is_edited(key) && self.steer_now(at)) {
                    self.set_halted(false);
                }
            }
            BoxAct::RemoveWaiting { key } => {
                let at = self.thread.queue().at_key(key);
                if let Some(message) = at.and_then(|at| self.thread.remove_queued(at)) {
                    self.discard(message.images);
                }
            }
            BoxAct::SendNext => {
                if self.can_send_next() {
                    self.set_halted(false);
                    self.thread.queue_mut().release();
                }
            }
            _ => return,
        }
        self.mind_first(first);
        self.mind_edit(was_edited);
        self.send_waiting();
        self.unsent_changed();
    }

    fn is_edited(&self, key: u64) -> bool {
        let edited = self.thread.queue().edited();
        edited.is_some_and(|(edited, _)| edited == key)
    }

    pub fn open_edit(&mut self, key: u64) {
        let can_edit = self.can_edit(key);
        let queue = self.thread.queue_mut();
        if can_edit
            && queue.editing().is_none()
            && let Some(at) = queue.at_key(key)
        {
            queue.edit(at);
        }
    }

    fn can_edit(&self, key: u64) -> bool {
        let is_prompt = self.is_waiting() && self.first_waiting() == Some(key);
        let mut queued = self.thread.queue().keyed();
        is_prompt || queued.any(|(at, message)| at == key && message.from.is_none())
    }

    pub(super) fn release_agents(&mut self) {
        let is_halted = self.halted;
        let queue = self.thread.queue_mut();
        let first = queue.messages().next();
        let is_agents = first.is_some_and(|message| message.from.is_some());
        if is_agents && !is_halted && !queue.starts_with_taken() {
            queue.release();
        }
    }

    pub(super) fn can_send_next(&self) -> bool {
        !self.waits
            && self.copy.is_shown()
            && self.thread.can_send_next()
            && self.refusal_of_queue().is_none()
    }

    pub(super) fn send_waiting(&mut self) {
        if self.thread.can_send_next() && self.refusal_of_queue().is_some() {
            self.thread.queue_mut().hold();
        }
        if self.can_send_next()
            && let Some(message) = self.thread.take_waiting()
        {
            self.submit(message);
        }
    }

    pub(super) fn steer(&mut self, message: Message) {
        if let Some(outgoing) = self.thread.steer(message) {
            self.steer_with(outgoing);
            self.tell(Told::Stirred);
        }
    }

    pub(super) fn steer_now(&mut self, at: usize) -> bool {
        let queued = self.thread.queue().messages().nth(at);
        let is_refused = queued.is_some_and(|message| self.refuses_pictures(&message.images));
        if is_refused || !self.thread.can_steer() {
            return false;
        }
        let message = self.thread.remove_queued(at);
        let is_steered = message.is_some();
        if let Some(message) = message {
            self.steer(message);
        }
        is_steered
    }
}
