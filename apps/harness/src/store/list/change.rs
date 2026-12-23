use std::collections::{HashMap, HashSet};

use super::convert::stored_app;
use super::entities::StoredApp;
use crate::store::record::{GroupId, GroupRecord, Record, Saved};
use crate::thread::ThreadId;
use crate::thread::message::ImageFile;

pub struct ThreadChange {
    pub record: Record,
    pub has_new_unsent: bool,
}

#[derive(Default)]
pub struct ListChange {
    pub app: Option<StoredApp>,
    pub groups: Vec<(GroupRecord, u32)>,
    pub gone_groups: Vec<GroupId>,
    pub threads: Vec<ThreadChange>,
}

impl ListChange {
    pub fn first(saved: &Saved) -> Self {
        Self {
            app: Some(stored_app(saved)),
            ..Self::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.app.is_none()
            && self.groups.is_empty()
            && self.gone_groups.is_empty()
            && self.threads.is_empty()
    }

    fn unless_empty(self) -> Option<Self> {
        (!self.is_empty()).then_some(self)
    }

    pub fn merge(&mut self, newer: Self) {
        self.app = newer.app.or(self.app.take());
        for (group, place) in newer.groups {
            self.groups.retain(|(old, _)| old.id != group.id);
            self.groups.push((group, place));
        }
        self.groups
            .retain(|(group, _)| !newer.gone_groups.contains(&group.id));
        self.gone_groups.extend(newer.gone_groups);
        for change in newer.threads {
            let id = change.record.id;
            match self.threads.iter_mut().find(|old| old.record.id == id) {
                Some(old) => {
                    old.record = change.record;
                    old.has_new_unsent |= change.has_new_unsent;
                }
                None => self.threads.push(change),
            }
        }
    }

    pub fn parts(self) -> Vec<Self> {
        let app = self.app.map(|app| Self {
            app: Some(app),
            ..Self::default()
        });
        let groups = self.groups.into_iter().map(|group| Self {
            groups: vec![group],
            ..Self::default()
        });
        let gone = self.gone_groups.into_iter().map(|group| Self {
            gone_groups: vec![group],
            ..Self::default()
        });
        let threads = self.threads.into_iter().map(|thread| Self {
            threads: vec![thread],
            ..Self::default()
        });
        let window = app.into_iter().chain(groups);
        window.chain(gone).chain(threads).collect()
    }

    pub fn take_out(&mut self, thread: ThreadId) -> Vec<ImageFile> {
        let out = self
            .threads
            .extract_if(.., |change| change.record.id == thread);
        out.flat_map(|change| change.record.images().cloned().collect::<Vec<_>>())
            .collect()
    }

    pub fn shows(&self, file: &ImageFile) -> bool {
        let mut records = self.threads.iter().map(|change| &change.record);
        records.any(|record| record.images().any(|image| image == file))
    }
}

#[derive(Default)]
pub struct Handed {
    app: StoredApp,
    groups: HashMap<GroupId, (GroupRecord, u32)>,
    threads: HashMap<ThreadId, Record>,
}

fn placed(saved: &Saved) -> impl Iterator<Item = (GroupRecord, u32)> {
    let groups = saved.groups.iter().cloned().enumerate();
    groups.map(|(place, group)| (group, place as u32))
}

impl Handed {
    pub fn of(saved: &Saved) -> Self {
        let threads = saved.threads.iter();
        Self {
            app: stored_app(saved),
            groups: placed(saved).map(|sent| (sent.0.id, sent)).collect(),
            threads: threads.map(|record| (record.id, record.clone())).collect(),
        }
    }

    fn app(&mut self, saved: &Saved) -> Option<StoredApp> {
        let app = stored_app(saved);
        if app == self.app {
            return None;
        }
        self.app.clone_from(&app);
        Some(app)
    }

    fn thread(&mut self, record: &Record) -> Option<ThreadChange> {
        let known = self.threads.get(&record.id);
        let is_same = match known {
            Some(known) => record.is_stored_as(known),
            None => !record.kept(),
        };
        if is_same {
            return None;
        }
        let has_new_unsent = known.is_none_or(|known| known.unsent != record.unsent);
        self.threads.insert(record.id, record.clone());
        Some(ThreadChange {
            record: record.clone(),
            has_new_unsent,
        })
    }

    pub fn all(&mut self, saved: &Saved) -> Option<ListChange> {
        let mut groups = Vec::new();
        let mut living = HashSet::new();
        for sent in placed(saved) {
            let id = sent.0.id;
            living.insert(id);
            if self.groups.get(&id) != Some(&sent) {
                self.groups.insert(id, sent.clone());
                groups.push(sent);
            }
        }
        let gone = self.groups.extract_if(|id, _| !living.contains(id));
        let gone_groups = gone.map(|(id, _)| id).collect();
        let threads = saved.threads.iter();
        let change = ListChange {
            groups,
            gone_groups,
            threads: threads.filter_map(|record| self.thread(record)).collect(),
            app: self.app(saved),
        };
        change.unless_empty()
    }

    pub fn one(&mut self, saved: &Saved, thread: ThreadId) -> Option<ListChange> {
        let record = saved.threads.iter().find(|record| record.id == thread);
        let changed = record.and_then(|record| self.thread(record));
        let change = ListChange {
            threads: changed.into_iter().collect(),
            app: self.app(saved),
            ..ListChange::default()
        };
        change.unless_empty()
    }

    pub fn forget(&mut self, thread: ThreadId) {
        self.threads.remove(&thread);
    }
}
