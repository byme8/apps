use std::cmp::Reverse;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Component, MAIN_SEPARATOR_STR, Path, PathBuf};

use gpui::SharedString;

use super::filter::FolderChoice;
use crate::harness::Harness;
use crate::store::record::{GroupId, Record, Saved};
use crate::thread::ThreadId;

pub const DRAFT: &str = "New thread";
const UNTITLED: &str = "Untitled thread";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    None,
    Finished,
    Working,
    Failed,
    Asking,
    Waiting,
}

impl Mark {
    pub fn label(self) -> Option<&'static str> {
        match self {
            Mark::None => None,
            Mark::Finished => Some("Finished"),
            Mark::Working => Some("Working"),
            Mark::Failed => Some("Failed"),
            Mark::Asking | Mark::Waiting => Some("Waiting for you"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SectionKey {
    Group(GroupId),
    Folder(PathBuf),
}

#[derive(Clone, Debug)]
pub struct Section {
    pub key: SectionKey,
    pub name: SharedString,
    pub tooltip: Option<SharedString>,
    pub collapsed: bool,
    pub rows: Vec<Row>,
}

impl Section {
    pub fn mark(&self) -> Mark {
        let strongest = self.rows.iter().map(|row| row.mark).max();
        strongest.unwrap_or(Mark::None)
    }
}

#[derive(Clone, Debug)]
pub struct Row {
    pub id: ThreadId,
    pub title: SharedString,
    pub folder: Option<SharedString>,
    pub agent: SharedString,
    pub used: u64,
    pub mark: Mark,
    pub unavailable: Option<SharedString>,
    pub has_session: bool,
    pub has_unsent: bool,
}

impl Row {
    pub fn asks_before_removal(&self) -> bool {
        let is_busy = matches!(self.mark, Mark::Working | Mark::Asking | Mark::Waiting);
        self.has_unsent || is_busy
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupName {
    pub id: GroupId,
    pub name: SharedString,
}

pub fn sections(
    saved: &Saved,
    harnesses: &[Harness],
    marks: &dyn Fn(ThreadId) -> Mark,
) -> Vec<Section> {
    let mut threads: Vec<&Record> = saved.threads.iter().filter(|r| r.started).collect();
    threads.sort_by_key(|record| Reverse((record.used, record.id.0)));
    let known = saved.known_folders();
    let filter = saved.filtered_folders();
    let names = folder_names(known.iter().copied());
    let is_shown = |folder: &Path| filter.is_empty() || filter.contains(&folder);
    threads.retain(|record| is_shown(&record.folder));
    let group_of = |record: &Record| {
        let known = |id: &GroupId| saved.groups.iter().any(|group| group.id == *id);
        record.group.filter(known)
    };

    let mut listed: Vec<Section> = saved
        .groups
        .iter()
        .map(|group| Section {
            key: SectionKey::Group(group.id),
            name: group.name.clone().into(),
            tooltip: None,
            collapsed: group.collapsed,
            rows: threads
                .iter()
                .filter(|record| group_of(record) == Some(group.id))
                .map(|record| {
                    let folder = names.get(record.folder.as_path()).cloned();
                    row(record, folder, harnesses, marks)
                })
                .collect(),
        })
        .collect();
    listed.retain(|section| filter.is_empty() || !section.rows.is_empty());

    for folder in known.into_iter().filter(|folder| is_shown(folder)) {
        let loose = threads.iter().filter(|record| group_of(record).is_none());
        let rows: Vec<Row> = loose
            .filter(|record| record.folder == folder)
            .map(|record| row(record, None, harnesses, marks))
            .collect();
        if rows.is_empty() && !saved.folders.iter().any(|added| added == folder) {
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

fn row(
    record: &Record,
    folder: Option<SharedString>,
    harnesses: &[Harness],
    marks: &dyn Fn(ThreadId) -> Mark,
) -> Row {
    let seen = if record.unseen {
        Mark::Finished
    } else {
        Mark::None
    };
    let agent = harnesses.iter().find(|h| h.id == record.harness);
    let known = harnesses.is_empty() || agent.is_some();
    Row {
        id: record.id,
        title: title_of(record),
        folder,
        agent: agent.map_or(&record.harness, |h| &h.name).clone().into(),
        used: record.used,
        mark: marks(record.id).max(seen),
        unavailable: (!known).then(|| {
            let id = &record.harness;
            format!("This version of Harness does not know the agent {id}.").into()
        }),
        has_session: record.session.is_some(),
        has_unsent: !record.unsent.is_empty(),
    }
}

pub fn title_of(record: &Record) -> SharedString {
    let title = record.title.as_deref().map(str::trim).unwrap_or_default();
    match (title, record.started) {
        ("", true) => UNTITLED.into(),
        ("", false) => DRAFT.into(),
        (title, _) => title.replace('\n', " ").into(),
    }
}

pub fn folder_name(folder: &Path) -> SharedString {
    last_parts(folder, 1).into()
}

fn parts(folder: &Path) -> Vec<&OsStr> {
    folder
        .components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name),
            _ => None,
        })
        .collect()
}

fn last_parts(folder: &Path, count: usize) -> String {
    let parts = parts(folder);
    if parts.is_empty() {
        return folder.display().to_string();
    }
    let shown: Vec<_> = parts[parts.len().saturating_sub(count)..]
        .iter()
        .map(|part| part.to_string_lossy())
        .collect();
    shown.join(MAIN_SEPARATOR_STR)
}

fn folder_names<'a>(folders: impl Iterator<Item = &'a Path>) -> HashMap<&'a Path, SharedString> {
    let mut depths: HashMap<&Path, usize> = folders.map(|folder| (folder, 1)).collect();
    loop {
        let mut sharing: HashMap<String, usize> = HashMap::new();
        for (folder, depth) in &depths {
            *sharing.entry(last_parts(folder, *depth)).or_default() += 1;
        }
        let mut grown = false;
        for (folder, depth) in &mut depths {
            let is_shared = sharing[&last_parts(folder, *depth)] > 1;
            if is_shared && *depth < parts(folder).len() {
                *depth += 1;
                grown = true;
            }
        }
        if !grown {
            break;
        }
    }
    depths
        .into_iter()
        .map(|(folder, depth)| (folder, last_parts(folder, depth).into()))
        .collect()
}
