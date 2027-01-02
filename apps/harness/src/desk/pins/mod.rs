use super::Desk;
use crate::store::now;
use crate::thread::ThreadId;
use crate::thread::pins::{By, Pins};
use crate::thread::transcript::Content;

impl Desk {
    pub(super) fn pins_of(&self, thread: ThreadId) -> Option<&Pins> {
        let talk = self.talks.get(&thread).filter(|talk| talk.is_read())?;
        Some(talk.thread.pins())
    }

    pub(super) fn pin_by_user(&mut self, thread: ThreadId, entry: u64) {
        if self.pins_of(thread).is_none() {
            return;
        }
        self.with_thread(thread, |talk| {
            let title = match talk.entry_in(None, entry).map(|entry| &entry.content) {
                Some(Content::Page(page)) => page.title.clone(),
                _ => return,
            };
            let pins = talk.thread.pins_mut();
            pins.pin_page(&title, entry, By::User, now());
        });
    }

    pub(super) fn unpin_by_user(&mut self, thread: ThreadId, name: &str) {
        let pins = self.pins_of(thread);
        if pins.is_some_and(|pins| pins.named(name).is_some()) {
            self.with_thread(thread, |talk| talk.thread.pins_mut().unpin(name));
        }
    }
}
