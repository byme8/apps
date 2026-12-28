use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use super::folder_names::folder_names;
use super::model::{Mark, Section, SectionKey};
use super::row::{Row, row};
use super::tree::{groups_of, others_below};
use crate::harness::Harness;
use crate::store::record::{Record, Saved};
use crate::thread::ThreadId;

pub fn settled_section(
    saved: &Saved,
    harnesses: &[Harness],
    marks: &dyn Fn(ThreadId) -> Mark,
) -> Vec<Section> {
    let threads = saved.settled_threads();
    if threads.is_empty() {
        return Vec::new();
    }
    let known = saved.known_folders().into_iter();
    let folders: HashSet<&Path> = known
        .chain(threads.iter().map(|record| record.folder.as_path()))
        .collect();
    let names = folder_names(folders.into_iter());
    let others = others_below(saved);
    let groups = groups_of(saved);
    let make = |record: &&Record| {
        let folder = names.get(record.folder.as_path()).cloned();
        let group = groups.get(&record.id).and_then(|group| saved.group(*group));
        Row {
            group: group.map(|group| group.name.clone().into()),
            others_below: others.get(&record.id).copied().unwrap_or(0),
            ..row(record, folder, harnesses, marks)
        }
    };
    vec![Section {
        key: SectionKey::Settled,
        name: Arc::default(),
        tooltip: None,
        collapsed: false,
        rows: threads.iter().map(make).collect(),
    }]
}
