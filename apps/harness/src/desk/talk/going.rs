use super::{Talk, Told};
use crate::desk::talk::queueing::Fate;
use crate::harness::names::Names;
use crate::thread::ending::{LastSaid, last_said};
use crate::thread::message::Message;
use crate::thread::sorting::{Piece, pieces};

impl Talk {
    pub fn last_said(&self) -> Option<LastSaid> {
        let transcript = self.thread.transcript();
        let said = || last_said(transcript.entries(), transcript.last_break());
        self.copy.is_shown().then(said)
    }

    pub fn last_pieces(&self, names: &Names) -> Option<Vec<Piece>> {
        let transcript = self.thread.transcript();
        let said = || pieces(transcript.entries(), transcript.last_break(), names);
        self.copy.is_shown().then(said)
    }

    pub fn say_go(&mut self, words: &'static str) {
        self.set_halted(false);
        self.going = Some(words);
        let message = Message::plain(words);
        let fate = self.fate();
        match fate {
            Fate::Held => self.thread.queue_mut().push_held(message),
            _ => self.thread.queue_mut().push(message),
        }
        match fate {
            Fate::Failed | Fate::Unreadable => self.retry(),
            _ => self.send_waiting(),
        }
        self.tell(Told::UnsentChanged);
    }

    pub(super) fn forget_go(&mut self, is_over: bool, said: &str) {
        if is_over || self.going == Some(said) {
            self.going = None;
        }
    }

    fn is_go(&self, message: &Message) -> bool {
        message.from.is_none() && self.going == Some(&*message.text)
    }

    pub(super) fn take_back_go(&mut self) {
        let at = self.thread.queue().messages().position(|m| self.is_go(m));
        if let Some(at) = at {
            self.thread.remove_queued(at);
            self.unsent_changed();
        }
    }

    pub(super) fn drop_go(&mut self, message: &Message) -> bool {
        if !self.is_go(message) {
            return false;
        }
        self.going = None;
        if self.thread.mode_due().is_some() {
            self.thread.queue_mut().put_first(message.clone());
        }
        self.unsent_changed();
        true
    }
}
