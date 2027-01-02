pub mod idle;
mod saving;
mod told;

use super::Desk;
use super::talk::written::Written;
use super::talk::{Opener, Talk, TalkStart};
use crate::thread::ThreadId;
use crate::thread::state::State;
use crate::thread::transcript::kept::Kept;

impl Desk {
    pub(super) fn open_talk(&mut self, thread: ThreadId) -> bool {
        self.open_talk_by(thread, Opener::User)
    }

    pub(super) fn open_talk_for_agent(&mut self, thread: ThreadId) -> bool {
        self.open_talk_by(thread, Opener::Agent)
    }

    pub(super) fn open_talk_by(&mut self, thread: ThreadId, opener: Opener) -> bool {
        if self.talks.contains_key(&thread) {
            return true;
        }
        let record = self.store.thread(thread);
        let Some(record) = record.or_else(|| self.forks.record(thread)) else {
            return false;
        };
        let is_returned = record.is_main && self.store.saved().apparatus.is_returned;
        let written = Written::kept(record, is_returned);
        let mut talk = Talk::open(TalkStart {
            record,
            opener,
            group: self.store.saved().group_of(thread),
            conversations: self.store.conversations().clone(),
            names: self.names.clone(),
            pictures: self.pictures.clone(),
            inbox: self.inbox.clone(),
        });
        talk.recall_written(written);
        talk.thread.heed_before(self.rows_before(record));
        self.talks.insert(thread, talk);
        self.touched.insert(thread);
        self.equip(thread);
        true
    }

    pub(super) fn opened(&mut self, thread: ThreadId) -> Option<&mut Talk> {
        self.open_talk(thread);
        self.talk_mut(thread)
    }

    pub(super) fn talk_mut(&mut self, thread: ThreadId) -> Option<&mut Talk> {
        let talk = self.talks.get_mut(&thread)?;
        self.touched.insert(thread);
        Some(talk)
    }

    pub(super) fn with_each_talk(&mut self, act: impl FnMut(&mut Talk)) {
        self.touched.extend(self.talks.keys());
        self.talks.values_mut().for_each(act);
    }

    pub(super) fn kept(&mut self, thread: ThreadId, kept: Result<Kept, String>) {
        if self.leaving.is_none() || self.forks.awaits(thread) {
            self.with_thread(thread, |talk| talk.show_copy(kept));
            self.run_acts_in(thread);
        }
    }

    pub(super) fn forget(&mut self, thread: ThreadId) {
        self.talks.remove(&thread);
        self.touched.remove(&thread);
        self.showing.forget(thread);
        self.timers.forget(thread);
        self.mark_changed(thread);
    }

    pub(super) fn drop_closed(&mut self) {
        if !self.store.is_saving() {
            return;
        }
        self.hear_touched();
        let is_done = |(thread, talk): &(&ThreadId, &Talk)| {
            let state = &talk.thread;
            let is_closed = *state.state() == State::Closed && !state.is_closing();
            is_closed && !talk.has_to_deliver() && !talk.is_adding() && !self.is_kept(**thread)
        };
        let done = self.talks.iter().filter(is_done);
        let done: Vec<ThreadId> = done.map(|(thread, _)| *thread).collect();
        for thread in done {
            self.save_now(thread);
            self.forget(thread);
        }
    }

    fn is_kept(&self, thread: ThreadId) -> bool {
        let mut windows = self.windows.iter();
        let is_due = self.has_box(thread) || self.keeps_for_fork(thread);
        is_due
            || windows.any(|window| window.visited.contains(&thread))
            || self.is_read_by_guest(thread)
    }
}
