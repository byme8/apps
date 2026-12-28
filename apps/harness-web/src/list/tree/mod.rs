pub mod folding;

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use super::folder_names::Names;
use super::model::Row;
use crate::store::record::{GroupId, Record, Saved};
use crate::store::tree::Tree;
use crate::thread::ThreadId;

pub fn placed<'a>(saved: &'a Saved, filter: &[&Path]) -> Vec<Tree<'a>> {
    let is_shown = |record: &Record| filter.is_empty() || filter.contains(&&*record.folder);
    let mut trees = saved.listed_trees();
    trees.retain(|tree| tree.branches.iter().any(|branch| is_shown(branch.record)));
    trees
}

pub fn others_below(saved: &Saved) -> HashMap<ThreadId, usize> {
    let mut others = HashMap::new();
    for tree in saved.trees() {
        let mut later: Vec<(usize, usize)> = Vec::new();
        for branch in tree.branches.iter().rev() {
            let mut below = 0;
            while let Some((_, count)) = later.pop_if(|(level, _)| *level > branch.level) {
                below += count;
            }
            later.push((branch.level, below + 1));
            others.insert(branch.record.id, below);
        }
    }
    others
}

pub fn groups_of(saved: &Saved) -> HashMap<ThreadId, GroupId> {
    let records: HashMap<ThreadId, &Record> = saved.threads.iter().map(|r| (r.id, r)).collect();
    let known: HashSet<GroupId> = saved.groups.iter().map(|group| group.id).collect();
    let mut found: HashMap<ThreadId, Option<GroupId>> = HashMap::new();
    for record in &saved.threads {
        let mut way = Vec::new();
        let mut at = record;
        let group = loop {
            if let Some(group) = found.get(&at.id) {
                break *group;
            }
            way.push(at.id);
            match at.parent.and_then(|parent| records.get(&parent)) {
                Some(parent) => at = parent,
                None => break at.group.filter(|group| known.contains(group)),
            }
        };
        found.extend(way.into_iter().map(|id| (id, group)));
    }
    let grouped = found.into_iter();
    grouped
        .filter_map(|(id, group)| Some((id, group?)))
        .collect()
}

pub fn rows(
    tree: &Tree<'_>,
    names: &Names<'_>,
    in_group: bool,
    make: &dyn Fn(&Record, Option<Arc<str>>) -> Row,
) -> Vec<Row> {
    let home = &tree.root().folder;
    let row = |record: &Record| {
        let is_named = in_group || record.folder != *home;
        let folder = names.get(record.folder.as_path()).filter(|_| is_named);
        make(record, folder.cloned())
    };
    let rows = tree.branches.iter().map(|branch| Row {
        level: branch.level,
        ..row(branch.record)
    });
    let mut rows: Vec<Row> = rows.collect();
    folding::count_below(&mut rows);
    folding::find_parents(&mut rows);
    rows
}
