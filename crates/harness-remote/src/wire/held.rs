use std::collections::HashSet;

use super::rows::{Entry, Picture, Row, RowChange};

impl Picture {
    pub fn change(&mut self, change: RowChange) {
        match change {
            RowChange::Entry { entry } => self.put(entry),
            RowChange::Grew { key, text: more } => {
                let at = self.entries.binary_search_by_key(&key, |entry| entry.key);
                let entry = at.ok().map(|at| &mut self.entries[at].row);
                if let Some(Row::Text { text, .. }) = entry {
                    text.push_str(&more);
                }
            }
            RowChange::Order { keys } => {
                let kept: HashSet<u64> = keys.into_iter().collect();
                self.entries.retain(|entry| kept.contains(&entry.key));
            }
            RowChange::Standing { standing } => self.standing = standing,
            RowChange::Unknown => {}
        }
    }

    pub fn earlier(&mut self, entries: Vec<Entry>, has_earlier: bool) {
        for entry in entries {
            self.put(entry);
        }
        self.has_earlier = has_earlier;
    }

    fn put(&mut self, entry: Entry) {
        match self.entries.binary_search_by_key(&entry.key, |one| one.key) {
            Ok(at) => self.entries[at] = entry,
            Err(at) => self.entries.insert(at, entry),
        }
    }
}
