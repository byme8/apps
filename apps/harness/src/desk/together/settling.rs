use crate::desk::listing::{mark_of, mark_with};
use crate::desk::{Desk, WindowName};
use crate::list::model::Mark;
use crate::store::record::Saved;
use crate::thread::ThreadId;

impl Desk {
    pub(in crate::desk) fn regroup<R>(&mut self, change: impl FnOnce(&mut Saved) -> R) -> R {
        let result = self.store.change(change);
        let saved = self.store.saved();
        for (thread, talk) in &mut self.talks {
            talk.heed_notes(saved.group_of(*thread));
        }
        result
    }

    pub(in crate::desk) fn stirred(&mut self, thread: ThreadId) {
        let is_settled = self.store.thread(thread).is_some_and(|r| r.is_settled());
        if is_settled && self.leaving.is_none() {
            self.regroup(|saved| saved.bring_back(&[thread]));
        }
    }

    pub(in crate::desk) fn settle_threads(&mut self, name: WindowName, threads: &[ThreadId]) {
        let threads = threads.iter().copied();
        let resting: Vec<ThreadId> = threads.filter(|id| !self.is_active(*id)).collect();
        let next = self.after(name, &resting);
        self.regroup(|saved| {
            let settled = saved.settle(&resting);
            let is_settled = |id: ThreadId| settled.contains(&id);
            for record in saved.threads.iter_mut().filter(|r| is_settled(r.id)) {
                record.unseen = false;
            }
        });
        self.leave_threads(&resting);
        self.go_to_next(name, next);
        for thread in resting {
            self.tend(thread);
        }
    }

    pub(in crate::desk) fn bring_back(&mut self, thread: ThreadId) {
        self.regroup(|saved| {
            let mut threads = saved.below(thread);
            threads.push(thread);
            saved.bring_back(&threads)
        });
    }

    pub(in crate::desk) fn is_active(&self, thread: ThreadId) -> bool {
        self.mark_now(thread).is_active()
    }

    pub(in crate::desk) fn mark_now(&self, thread: ThreadId) -> Mark {
        let mark = match self.talks.get(&thread) {
            Some(talk) => mark_with(self.store.thread(thread), Some(mark_of(talk))),
            None => self.mark(thread),
        };
        let is_asking = matches!(mark, Mark::Waiting | Mark::Asking);
        if self.reports.keeps(thread) && !is_asking {
            return Mark::Working;
        }
        mark
    }
}
