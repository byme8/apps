use std::cmp::Reverse;
use std::collections::HashSet;

use super::Tree;
use crate::store::record::{GroupId, Record, Saved};
use crate::thread::ThreadId;

impl Record {
    pub fn is_listed(&self) -> bool {
        self.started && !self.aside
    }

    pub fn is_settled(&self) -> bool {
        self.started && self.aside
    }
}

impl Saved {
    pub fn listed_trees(&self) -> Vec<Tree<'_>> {
        self.trees_of(|record| !record.aside)
    }

    pub fn has_rows_in(&self, group: GroupId) -> bool {
        let mut rows = self.threads.iter().filter(|record| !record.aside);
        rows.any(|record| {
            let own = self.group_of(record.id);
            own.is_some_and(|own| own.id == group)
        })
    }

    pub fn listed_below(&self, thread: ThreadId) -> Vec<ThreadId> {
        let listed = self.threads.iter().filter(|record| record.is_listed());
        let listed: HashSet<ThreadId> = listed.map(|record| record.id).collect();
        let mut below = self.below(thread);
        below.retain(|id| listed.contains(id));
        below
    }

    pub fn listed_in(&self, group: GroupId) -> usize {
        let listed = self.threads.iter().filter(|record| record.is_listed());
        let inside = |record: &&Record| {
            let own = self.group_of(record.id);
            own.is_some_and(|own| own.id == group)
        };
        listed.filter(inside).count()
    }

    pub fn settled_threads(&self) -> Vec<&Record> {
        let settled = self.threads.iter().filter(|record| record.is_settled());
        let mut settled: Vec<&Record> = settled.collect();
        settled.sort_by_key(|record| Reverse((record.used, record.id.0)));
        settled
    }

    pub fn settle(&mut self, threads: &[ThreadId]) -> Vec<ThreadId> {
        self.put(threads, true)
    }

    pub fn bring_back(&mut self, threads: &[ThreadId]) -> Vec<ThreadId> {
        self.put(threads, false)
    }

    fn put(&mut self, threads: &[ThreadId], aside: bool) -> Vec<ThreadId> {
        let changes = |r: &&mut Record| r.started && r.aside != aside && threads.contains(&r.id);
        let mut changed = Vec::new();
        for record in self.threads.iter_mut().filter(changes) {
            record.aside = aside;
            changed.push(record.id);
        }
        changed
    }
}
