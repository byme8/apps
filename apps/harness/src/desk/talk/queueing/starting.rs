use crate::desk::talk::{Talk, Told};
use crate::thread::message::Message;

impl Talk {
    pub fn is_waiting(&self) -> bool {
        self.waits
    }

    pub fn edits_prompt(&self) -> bool {
        self.waits && self.thread.queue().editing() == Some(0)
    }

    pub fn starts_after_edit(&self) -> bool {
        self.is_due && self.edits_prompt()
    }

    pub fn end_waiting(&mut self) {
        self.waits = false;
        self.is_due = false;
        self.tell(Told::UnsentChanged);
    }

    pub fn start(&mut self) {
        if !self.waits {
            return;
        }
        if self.edits_prompt() {
            self.is_due = true;
            self.tell(Told::UnsentChanged);
            return;
        }
        self.set_halted(false);
        self.thread.queue_mut().release();
        self.end_waiting();
        self.send_waiting();
    }

    pub(in crate::desk::talk) fn start_with(&mut self, message: Message) {
        self.thread.queue_mut().push_held(message);
        self.tell(Told::Started);
        self.unsent_changed();
    }

    pub(super) fn first_waiting(&self) -> Option<u64> {
        self.thread.queue().keyed().next().map(|(key, _)| key)
    }

    pub(super) fn mind_first(&mut self, first: Option<u64>) {
        let is_gone = first.is_some_and(|key| self.thread.queue().at_key(key).is_none());
        if is_gone && (self.waits || !self.thread.is_busy()) {
            self.end_waiting();
            self.tell(Told::PromptRemoved);
        }
    }

    pub(super) fn mind_edit(&mut self, was_edited: bool) {
        let is_edited = self.edits_prompt();
        if was_edited != is_edited {
            self.tell(Told::PromptEdited(is_edited));
        }
        if self.is_due && !is_edited {
            self.tell(Told::Started);
        }
    }
}
