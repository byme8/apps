use std::collections::{HashMap, HashSet};

use crate::store::record::{Record, Saved};
use crate::thread::ThreadId;

impl Saved {
    pub(in crate::store) fn mend_trees(&mut self) {
        let ids: HashSet<ThreadId> = self.threads.iter().map(|record| record.id).collect();
        let mut parents: HashMap<ThreadId, ThreadId> = self
            .threads
            .iter()
            .filter_map(|record| Some((record.id, record.parent?)))
            .filter(|(id, parent)| id != parent && ids.contains(parent))
            .collect();
        let mut starts: Vec<ThreadId> = parents.keys().copied().collect();
        starts.sort_by_key(|id| id.0);
        for start in starts {
            let mut visited = HashSet::new();
            let mut at = start;
            while let Some(parent) = parents.get(&at).copied() {
                if parent == start {
                    parents.remove(&start);
                    break;
                }
                if !visited.insert(parent) {
                    break;
                }
                at = parent;
            }
        }
        for record in &mut self.threads {
            record.parent = parents.get(&record.id).copied();
            if record.parent.is_some() {
                record.group = None;
            }
        }
    }

    pub(in crate::store) fn lift_below(&mut self, removed: &Record) {
        let below = |record: &&mut Record| record.parent == Some(removed.id);
        for record in self.threads.iter_mut().filter(below) {
            record.parent = removed.parent;
            if removed.parent.is_none() {
                record.group = removed.group;
            }
        }
    }
}
