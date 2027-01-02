use super::Desk;
use crate::store::now;
use crate::thread::pins::{By, Pinning, Pins, What, same_name};
use crate::thread::{Thread, ThreadId};
use crate::thread::transcript::Content;

const PINNED: &str = " and pinned";
const REPLACED: &str = " and pinned in place of the older one";
const HAS_NOTE: &str = ". It is not pinned: a note has that name";
const HAS_NEWER: &str = ". The pin shows a newer page of that title";

fn newest_named(thread: &Thread, name: &str) -> Option<(u64, String)> {
    let name = same_name(name);
    let mut entries = thread.transcript().entries().iter().rev();
    entries.find_map(|entry| match &entry.content {
        Content::Page(page) if same_name(&page.title) == name => {
            Some((entry.key, page.title.clone()))
        }
        _ => None,
    })
}

pub(super) fn pin_shown(
    thread: &mut Thread,
    key: u64,
    title: &str,
    is_to_pin: bool,
) -> &'static str {
    let pinned = thread.pins().named(title).map(|pin| &pin.what);
    let is_pinned = matches!(pinned, Some(What::Page { .. }));
    if !is_to_pin && !is_pinned {
        return "";
    }
    let Some((newest, name)) = newest_named(thread, title) else {
        return "";
    };
    if newest != key && pinned == Some(&What::Page { entry: newest }) {
        return HAS_NEWER;
    }
    let pins = thread.pins_mut();
    match pins.pin_page(&name, newest, By::Agent, now()) {
        Pinning::HasNote => HAS_NOTE,
        _ if newest != key => HAS_NEWER,
        Pinning::New => PINNED,
        Pinning::Replaced => REPLACED,
    }
}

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
