pub mod anchoring;
pub mod dragging;
pub mod folding;
pub mod moving;

use std::collections::HashMap;
use std::path::Path;

use gpui::SharedString;

use super::folder_names::Names;
use super::model::Row;
use crate::store::record::{Record, Saved};
use crate::store::tree::Tree;
use crate::thread::ThreadId;

const ROOT_INDENT: f32 = 36.0;
const STEP: f32 = 12.0;
const MOST_STEPS: usize = 4;

pub fn placed<'a>(saved: &'a Saved, filter: &[&Path]) -> Vec<Tree<'a>> {
    let is_shown = |record: &Record| filter.is_empty() || filter.contains(&&*record.folder);
    let mut trees = saved.listed_trees();
    trees.retain(|tree| tree.branches.iter().any(|branch| is_shown(branch.record)));
    trees
}

pub fn others_below(saved: &Saved) -> HashMap<ThreadId, usize> {
    let mut others = HashMap::new();
    for tree in saved.trees() {
        for (at, branch) in tree.branches.iter().enumerate() {
            let after = tree.branches[at + 1..].iter();
            let below = after.take_while(|other| other.level > branch.level);
            others.insert(branch.record.id, below.count());
        }
    }
    others
}

pub fn rows(
    tree: &Tree<'_>,
    names: &Names<'_>,
    in_group: bool,
    make: &dyn Fn(&Record, Option<SharedString>) -> Row,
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
    rows
}

pub fn indent(level: usize) -> f32 {
    ROOT_INDENT + STEP * level.min(MOST_STEPS) as f32
}
