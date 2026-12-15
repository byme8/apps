use std::collections::HashMap;

use super::status::Entry;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Change {
    Added,
    Deleted,
    Modified,
}

fn change(e: &Entry) -> Change {
    if e.untracked || e.index == 'A' {
        Change::Added
    } else if e.index == 'D' || e.work == 'D' {
        Change::Deleted
    } else {
        Change::Modified
    }
}

pub fn by_path(entries: &[Entry]) -> HashMap<String, Change> {
    let mut map: HashMap<String, Change> = HashMap::new();
    for e in entries {
        let c = change(e);
        let mut path = e.path.trim_end_matches('/');
        loop {
            let slot = map.entry(path.to_string()).or_insert(c);
            *slot = (*slot).max(c);
            match path.rsplit_once('/') {
                Some((parent, _)) => path = parent,
                None => break,
            }
        }
    }
    map
}
