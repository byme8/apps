mod mending;
mod settled;

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use super::record::{GroupId, GroupRecord, Record, Saved};
use crate::thread::ThreadId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Under(ThreadId),
    Group(GroupId),
    Folder,
}

impl Place {
    pub fn put(self, record: &mut Record) -> bool {
        let (parent, group) = match self {
            Place::Under(parent) => (Some(parent), None),
            Place::Group(group) => (None, Some(group)),
            Place::Folder => (None, None),
        };
        let is_new = (record.parent, record.group) != (parent, group);
        record.parent = parent;
        record.group = group;
        is_new
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Misplaced {
    Missing,
    Circle,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moved {
    pub moved: usize,
    pub along: usize,
    pub already: usize,
    pub kept_below: Vec<ThreadId>,
}

pub struct Branch<'a> {
    pub record: &'a Record,
    pub level: usize,
}

pub struct Tree<'a> {
    pub used: u64,
    pub branches: Vec<Branch<'a>>,
}

impl<'a> Tree<'a> {
    fn grown(root: &'a Record, below: &HashMap<ThreadId, Vec<&'a Record>>) -> Self {
        let mut used = root.used;
        let mut branches = Vec::new();
        let mut left = vec![Branch {
            record: root,
            level: 0,
        }];
        while let Some(branch) = left.pop() {
            let level = branch.level + 1;
            let children = below.get(&branch.record.id).into_iter().flatten().rev();
            left.extend(children.map(|record| Branch { record, level }));
            if branch.record.started {
                used = used.max(branch.record.used);
            }
            branches.push(branch);
        }
        Self { used, branches }
    }

    pub fn root(&self) -> &'a Record {
        self.branches[0].record
    }
}

impl Saved {
    pub fn trees(&self) -> Vec<Tree<'_>> {
        self.trees_of(|record| record.started && !record.is_main)
    }

    fn trees_of(&self, is_in: impl Fn(&Record) -> bool) -> Vec<Tree<'_>> {
        let ids: HashMap<ThreadId, &Record> = self.threads.iter().map(|r| (r.id, r)).collect();
        let parent = |of: &&Record| ids.get(&of.parent?).copied();
        let mut below: HashMap<ThreadId, Vec<&Record>> = HashMap::new();
        let mut roots = Vec::new();
        for record in self.threads.iter().filter(|record| is_in(record)) {
            let mut above = std::iter::successors(parent(&record), parent);
            match above.find(|above| is_in(above)).map(|above| above.id) {
                Some(parent) => below.entry(parent).or_default().push(record),
                None => roots.push(record),
            }
        }
        for children in below.values_mut() {
            children.sort_by_key(|record| (record.created, record.id.0));
        }
        let mut trees: Vec<Tree> = roots
            .into_iter()
            .map(|root| Tree::grown(root, &below))
            .collect();
        trees.sort_by_key(|tree| Reverse((tree.used, tree.root().id.0)));
        trees
    }

    pub fn below(&self, thread: ThreadId) -> Vec<ThreadId> {
        let below = self.trees().iter().find_map(|tree| {
            let mut branches = tree.branches.iter();
            let level = branches.find(|branch| branch.record.id == thread)?.level;
            let below = branches.take_while(|branch| branch.level > level);
            Some(below.map(|branch| branch.record.id).collect())
        });
        below.unwrap_or_default()
    }

    pub fn place(&mut self, thread: ThreadId, place: Place) -> Result<(), Misplaced> {
        let placed = self.place_all(&[thread], place);
        placed.map(|_| ()).map_err(|(_, why)| why)
    }

    fn has(&self, place: Place) -> bool {
        match place {
            Place::Under(parent) => {
                let mut started = self.threads.iter().filter(|record| record.started);
                started.any(|record| record.id == parent && !record.is_main)
            }
            Place::Group(group) => self.groups.iter().any(|known| known.id == group),
            Place::Folder => true,
        }
    }

    pub fn place_all(
        &mut self,
        threads: &[ThreadId],
        place: Place,
    ) -> Result<Moved, (ThreadId, Misplaced)> {
        let mut listed = threads.to_vec();
        listed.sort_by_key(|id| id.0);
        listed.dedup();
        let Some(first) = listed.first().copied() else {
            return Ok(Moved::default());
        };
        let parents: HashMap<ThreadId, Option<ThreadId>> = self
            .threads
            .iter()
            .filter(|record| !record.is_main)
            .map(|record| (record.id, record.parent))
            .collect();
        if let Some(missing) = listed.iter().find(|id| !parents.contains_key(id)) {
            return Err((*missing, Misplaced::Missing));
        }
        if !self.has(place) {
            return Err((first, Misplaced::Missing));
        }
        let parent = |id: &ThreadId| parents.get(id).copied().flatten();
        let above = |id: ThreadId| std::iter::successors(parent(&id), parent);
        let wanted: HashSet<ThreadId> = listed.iter().copied().collect();
        let (kept_below, tops): (Vec<ThreadId>, Vec<ThreadId>) = listed
            .into_iter()
            .partition(|id| above(*id).any(|above| wanted.contains(&above)));
        let tops: HashSet<ThreadId> = tops.into_iter().collect();
        if let Place::Under(target) = place {
            let mut way = std::iter::once(target).chain(above(target));
            if let Some(top) = way.find(|id| tops.contains(id)) {
                return Err((top, Misplaced::Circle));
            }
        }
        let started = self.threads.iter().filter(|record| record.started);
        let started: Vec<ThreadId> = started.map(|record| record.id).collect();
        let mut moving = HashSet::new();
        for record in self.threads.iter_mut().filter(|r| tops.contains(&r.id)) {
            if place.put(record) {
                moving.insert(record.id);
            }
        }
        let goes_along = |id: &&ThreadId| above(**id).any(|above| moving.contains(&above));
        Ok(Moved {
            moved: moving.len(),
            along: started.iter().filter(goes_along).count(),
            already: tops.len() - moving.len(),
            kept_below,
        })
    }

    pub fn group_of(&self, thread: ThreadId) -> Option<&GroupRecord> {
        let record = |id: ThreadId| self.threads.iter().find(|record| record.id == id);
        let parent = |of: &&Record| of.parent.and_then(record);
        let root = std::iter::successors(record(thread), parent).last()?;
        self.group(root.group?)
    }

    pub fn folded_above(&self, thread: ThreadId) -> Vec<ThreadId> {
        let record = |id: ThreadId| self.threads.iter().find(|record| record.id == id);
        let parent = |of: &&Record| of.parent.and_then(record);
        let above = std::iter::successors(record(thread).as_ref().and_then(parent), parent);
        above
            .filter(|record| record.folded && !record.aside)
            .map(|record| record.id)
            .collect()
    }
}
