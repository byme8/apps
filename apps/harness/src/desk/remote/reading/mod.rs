mod rows;
mod showing;
mod standing;
pub mod viewed;

use harness_remote::wire::FromHost;

use crate::desk::Desk;
use crate::thread::ThreadId;

pub(super) const NOT_SHOWN: &str = "This Mac does not show that thread. It may be settled or removed.";

fn not_shown(thread: ThreadId) -> FromHost {
    FromHost::NotOpen {
        thread: thread.0,
        why: NOT_SHOWN.to_string(),
    }
}

impl Desk {
    pub(super) fn may_show(&self, thread: ThreadId) -> bool {
        let record = self.store.thread(thread);
        record.is_some_and(|record| record.is_listed())
    }

    pub(super) fn guest_opens(&mut self, link: u64, thread: ThreadId) {
        if !self.may_show(thread) {
            self.remote.guests.close(link);
            self.send_to(link, &not_shown(thread));
            return;
        }
        self.remote.guests.open(link, thread);
        self.open_talk(thread);
        self.tend(thread);
        self.see_for_guest(link);
    }

    pub(super) fn guest_looks(&mut self, link: u64, is_looking: bool) {
        self.remote.guests.look(link, is_looking);
        self.see_for_guest(link);
    }

    fn see_for_guest(&mut self, link: u64) {
        if let Some(thread) = self.remote.guests.looked_at_by(link) {
            self.see(thread);
        }
    }

    pub(super) fn guest_wants_older(&mut self, link: u64, thread: ThreadId, before: u64) {
        let is_shown = self.may_show(thread);
        if is_shown && self.is_behind(link) {
            return;
        }
        let viewed = self.remote.guests.viewed_mut(link);
        let Some(viewed) = viewed.filter(|viewed| is_shown && viewed.thread == thread) else {
            self.send_to(link, &not_shown(thread));
            return;
        };
        let talk = self.talks.get(&thread);
        if let Some(earlier) = talk.and_then(|talk| viewed.earlier(talk, before)) {
            self.send_to(link, &earlier);
        }
    }

    pub(in crate::desk) fn is_read_by_guest(&self, thread: ThreadId) -> bool {
        self.remote.guests.reads(thread)
    }

    pub(in crate::desk) fn is_seen_by_guest(&self, thread: ThreadId) -> bool {
        self.remote.guests.looks_at(thread)
    }
}
