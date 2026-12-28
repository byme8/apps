use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub use super::folder_names::folder_name;
use super::folder_names::folder_names;
pub use super::naming::{TITLE_LENGTH, UNTITLED, first_line, title_of};
pub use super::row::Row;
use super::row::row;
use super::tree;
use crate::harness::Harness;
use crate::store::record::{GroupId, Record, Saved};
use crate::thread::ThreadId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderChoice {
    pub path: PathBuf,
    pub name: Arc<str>,
    pub is_chosen: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    None,
    Finished,
    Working,
    Held,
    Failed,
    Asking,
    Waiting,
}

impl Mark {
    pub fn is_active(self) -> bool {
        matches!(self, Mark::Working | Mark::Asking | Mark::Waiting)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SectionKey {
    Group(GroupId),
    Folder(PathBuf),
    Settled,
}

#[derive(Clone, Debug)]
pub struct Section {
    pub key: SectionKey,
    pub name: Arc<str>,
    pub tooltip: Option<Arc<str>>,
    pub collapsed: bool,
    pub rows: Vec<Row>,
}

impl Section {
    pub fn mark(&self) -> Mark {
        let strongest = self.rows.iter().map(|row| row.mark).max();
        strongest.unwrap_or(Mark::None)
    }

    pub fn group(&self) -> Option<GroupId> {
        match self.key {
            SectionKey::Group(group) => Some(group),
            SectionKey::Folder(_) | SectionKey::Settled => None,
        }
    }
}

fn filled_groups(saved: &Saved, groups: &HashMap<ThreadId, GroupId>) -> HashSet<GroupId> {
    let rows = saved.threads.iter().filter(|record| !record.aside);
    rows.filter_map(|record| groups.get(&record.id).copied())
        .collect()
}

pub fn sections(
    saved: &Saved,
    harnesses: &[Harness],
    marks: &dyn Fn(ThreadId) -> Mark,
) -> Vec<Section> {
    sections_in(saved, &saved.filtered_folders(), harnesses, marks)
}

pub fn sections_in(
    saved: &Saved,
    filter: &[&Path],
    harnesses: &[Harness],
    marks: &dyn Fn(ThreadId) -> Mark,
) -> Vec<Section> {
    let known = saved.known_folders();
    let names = folder_names(known.iter().copied());
    let is_shown = |folder: &Path| filter.is_empty() || filter.contains(&folder);
    let groups = tree::groups_of(saved);
    let others = tree::others_below(saved);
    let make = |record: &Record, folder| Row {
        others_below: others.get(&record.id).copied().unwrap_or(0),
        ..row(record, folder, harnesses, marks)
    };
    let mut in_groups: HashMap<GroupId, Vec<Row>> = HashMap::new();
    let mut in_folders: HashMap<&Path, Vec<Row>> = HashMap::new();
    for tree in tree::placed(saved, filter) {
        let root = tree.root();
        let group = groups.get(&root.id);
        let rows = tree::rows(&tree, &names, group.is_some(), &make);
        let section = match group {
            Some(group) => in_groups.entry(*group).or_default(),
            None => in_folders.entry(&root.folder).or_default(),
        };
        section.extend(rows);
    }
    let filled = filled_groups(saved, &groups);
    let is_listed = |section: &Section| {
        let is_empty =
            |id: GroupId| filter.is_empty() || !section.rows.is_empty() || !filled.contains(&id);
        section.group().is_none_or(is_empty)
    };
    let mut listed: Vec<Section> = saved
        .groups
        .iter()
        .map(|group| Section {
            key: SectionKey::Group(group.id),
            name: group.name.clone().into(),
            tooltip: None,
            collapsed: group.collapsed,
            rows: in_groups.remove(&group.id).unwrap_or_default(),
        })
        .filter(is_listed)
        .collect();

    for folder in known {
        let rows = in_folders.remove(folder).unwrap_or_default();
        let is_added = saved.folders.iter().any(|added| added == folder);
        if rows.is_empty() && !(is_added && is_shown(folder)) {
            continue;
        }
        listed.push(Section {
            key: SectionKey::Folder(folder.to_path_buf()),
            name: names.get(folder).cloned().unwrap_or_default(),
            tooltip: Some(folder.display().to_string().into()),
            collapsed: saved.collapsed_folders.iter().any(|shut| shut == folder),
            rows,
        });
    }
    listed
}

pub fn folder_choices(saved: &Saved) -> Vec<FolderChoice> {
    let known = saved.known_folders();
    let filter = saved.filtered_folders();
    let names = folder_names(known.iter().copied());
    let choice = |folder: &&Path| FolderChoice {
        path: folder.to_path_buf(),
        name: names.get(folder).cloned().unwrap_or_default(),
        is_chosen: filter.contains(folder),
    };
    known.iter().map(choice).collect()
}
