use std::path::{Path, PathBuf};

use gpui::SharedString;

use super::filter::FolderChoice;
pub use super::folder_names::folder_name;
use super::folder_names::folder_names;
use super::tree;
use crate::harness::Harness;
use crate::store::record::{GroupId, Record, Saved};
use crate::store::tree::Tree;
use crate::thread::{ThreadId, cited_message};

pub const DRAFT: &str = "New thread";
pub const UNTITLED: &str = "Untitled thread";
pub const TITLE_LENGTH: usize = 80;
pub const NO_NAME: &str = "Enter a name.";
const LONG_NAME: &str = "A name has at most 80 characters.";

pub fn first_line(message: &str) -> Option<String> {
    let cited = cited_message::parse(message);
    let text = cited.as_ref().map_or(message, |(_, text)| text.as_str());
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    Some(line.chars().take(TITLE_LENGTH).collect())
}

pub fn given_name(typed: &str) -> Result<String, &'static str> {
    let words: Vec<&str> = typed.split_whitespace().collect();
    let name = words.join(" ");
    if name.is_empty() {
        return Err(NO_NAME);
    }
    if name.chars().count() > TITLE_LENGTH {
        return Err(LONG_NAME);
    }
    Ok(name)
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
    pub fn label(self) -> Option<&'static str> {
        match self {
            Mark::None => None,
            Mark::Finished => Some("Finished"),
            Mark::Working => Some("Working"),
            Mark::Failed => Some("Failed"),
            Mark::Held | Mark::Asking | Mark::Waiting => Some("Waiting for you"),
        }
    }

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
    pub home: PathBuf,
    pub folder: Option<SharedString>,
    pub group: Option<SharedString>,
    pub agent: SharedString,
    pub used: u64,
    pub is_draft: bool,
    pub mark: Mark,
    pub unavailable: Option<SharedString>,
    pub has_session: bool,
    pub has_unsent: bool,
    pub level: usize,
    pub folded: bool,
    pub below: usize,
    pub mark_below: Mark,
    pub others_below: usize,
}

impl Row {
    pub fn asks_before_removal(&self) -> bool {
        self.others_below > 0 || self.has_unsent || self.mark.is_active()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupName {
    pub id: GroupId,
    pub name: SharedString,
    pub has_notes: bool,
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
    let placed = tree::placed(saved, filter);
    let group_of = |tree: &Tree| saved.group_of(tree.root().id).map(|group| group.id);
    let groups = placed.iter().map(group_of);
    let trees: Vec<(Option<GroupId>, &Tree)> = groups.zip(&placed).collect();
    let others = tree::others_below(saved);
    let make = |record: &Record, folder| Row {
        others_below: others.get(&record.id).copied().unwrap_or(0),
        ..row(record, folder, harnesses, marks)
    };

    let mut listed: Vec<Section> = saved
        .groups
        .iter()
        .map(|group| Section {
            key: SectionKey::Group(group.id),
            name: group.name.clone().into(),
            tooltip: None,
            collapsed: group.collapsed,
            rows: trees
                .iter()
                .filter(|(own, _)| *own == Some(group.id))
                .flat_map(|(_, tree)| tree::rows(tree, &names, true, &make))
                .collect(),
        })
        .collect();
    listed.retain(|section| {
        let SectionKey::Group(id) = section.key else {
            return true;
        };
        filter.is_empty() || !section.rows.is_empty() || !saved.has_rows_in(id)
    });

    for folder in known {
        let loose = trees.iter().filter(|(group, _)| group.is_none());
        let rows: Vec<Row> = loose
            .filter(|(_, tree)| tree.root().folder == folder)
            .flat_map(|(_, tree)| tree::rows(tree, &names, false, &make))
            .collect();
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

pub(super) fn row(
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
    let is_named = record.started || record.has_given_title;
    let begun = first_line(&record.unsent.text).filter(|_| !is_named);
    Row {
        id: record.id,
        title: begun.map_or_else(|| title_of(record), SharedString::from),
        home: record.folder.clone(),
        folder,
        group: None,
        agent: agent.map_or(&record.harness, |h| &h.name).clone().into(),
        used: record.used,
        is_draft: !record.started,
        mark: marks(record.id).max(seen),
        unavailable: (!known).then(|| {
            let id = &record.harness;
            format!("This version of Harness does not know the agent {id}.").into()
        }),
        has_session: record.session.is_some(),
        has_unsent: !record.unsent.is_empty(),
        level: 0,
        folded: record.folded,
        below: 0,
        mark_below: Mark::None,
        others_below: 0,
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
