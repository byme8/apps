use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::model::{self, FolderChoice, Row, Section, SectionKey};
use super::tree::folding;
use crate::link::around::together::{GroupItem, Placed};
use crate::link::threads::{Folder, ListEntry, ListItem, Mark, RunItem, ThreadItem};
use crate::store::record::{GroupId, GroupRecord, Saved};
use crate::thread::ThreadId;

const FOLDER: &str = "f:";
const GROUP: &str = "g:";
const THREAD: &str = "t:";
const RUN: &str = "s:";

pub type Runs = BTreeMap<ThreadId, Vec<RunItem>>;

impl From<model::Mark> for Mark {
    fn from(mark: model::Mark) -> Self {
        match mark {
            model::Mark::None => Mark::None,
            model::Mark::Finished => Mark::Finished,
            model::Mark::Working => Mark::Working,
            model::Mark::Held => Mark::Held,
            model::Mark::Failed => Mark::Failed,
            model::Mark::Asking => Mark::Asking,
            model::Mark::Waiting => Mark::Waiting,
        }
    }
}

pub fn section_of(key: &str) -> Option<SectionKey> {
    if let Some(folder) = key.strip_prefix(FOLDER) {
        return Some(SectionKey::Folder(PathBuf::from(folder)));
    }
    let group = key.strip_prefix(GROUP)?.parse().ok()?;
    Some(SectionKey::Group(GroupId(group)))
}

impl GroupItem {
    fn of(section: &Section, groups: &[GroupRecord], mark: Mark) -> Option<Self> {
        let id = section.group()?;
        let at = groups.iter().position(|group| group.id == id)?;
        Some(Self {
            group: id.0,
            name: section.name.to_string(),
            count: section.rows.len(),
            is_collapsed: section.collapsed,
            mark,
            has_notes: !groups[at].notes.is_empty(),
            is_first: at == 0,
            is_last: at + 1 == groups.len(),
        })
    }
}

impl Placed {
    pub fn of(row: &Row, section: &Section) -> Self {
        let is_settled = section.key == SectionKey::Settled;
        Self {
            parent: row.parent.map(|parent| parent.0),
            group: section.group().map(|group| group.0),
            below: row.below,
            is_folded: row.is_folded(),
            can_settle: !is_settled && row.can_settle(),
            asks_to_settle: row.settles_below,
            is_settled,
        }
    }
}

fn header(section: &Section, groups: &[GroupRecord]) -> Option<ListEntry> {
    let mark = if section.collapsed {
        section.mark()
    } else {
        model::Mark::None
    };
    let folder = match &section.key {
        SectionKey::Folder(folder) => folder.display().to_string(),
        SectionKey::Group(id) => {
            return Some(ListEntry {
                key: format!("{GROUP}{}", id.0),
                item: ListItem::Group(GroupItem::of(section, groups, mark.into())?),
            });
        }
        SectionKey::Settled => return None,
    };
    let key = format!("{FOLDER}{folder}");
    let item = ListItem::Section {
        name: section.name.to_string(),
        tooltip: section.tooltip.as_deref().map(str::to_string),
        folder: Some(folder),
        count: section.rows.len(),
        is_collapsed: section.collapsed,
        mark: mark.into(),
    };
    Some(ListEntry { key, item })
}

fn thread(row: &Row, section: &Section) -> ListEntry {
    let item = ThreadItem {
        id: row.id.0,
        title: row.title.to_string(),
        folder: row.folder.as_deref().map(str::to_string),
        agent: row.agent.to_string(),
        used: row.used,
        is_draft: row.is_draft,
        mark: row.shown_mark().into(),
        unavailable: row.unavailable.as_deref().map(str::to_string),
        has_session: row.has_session,
        has_unsent: row.has_unsent,
        asks_before_removal: row.asks_before_removal(),
        level: row.level,
        placed: Placed::of(row, section),
        group_name: row.group.as_deref().map(str::to_string),
    };
    ListEntry {
        key: format!("{THREAD}{}", row.id.0),
        item: ListItem::Thread(Box::new(item)),
    }
}

fn runs_under<'a>(row: &Row, runs: &'a Runs) -> impl Iterator<Item = ListEntry> + use<'a> {
    let level = row.level + 1;
    let own = runs.get(&row.id).filter(|_| !row.is_folded());
    own.into_iter().flatten().map(move |run| ListEntry {
        key: format!("{RUN}{}:{}", run.thread, run.id),
        item: ListItem::Run(RunItem {
            level,
            ..run.clone()
        }),
    })
}

pub fn items(sections: &[Section], groups: &[GroupRecord], runs: &Runs) -> Vec<ListEntry> {
    let mut items = Vec::new();
    for section in sections {
        items.extend(header(section, groups));
        if section.collapsed {
            continue;
        }
        for at in folding::shown(&section.rows) {
            let row = &section.rows[at];
            items.push(thread(row, section));
            items.extend(runs_under(row, runs));
        }
    }
    items
}

pub fn folders(saved: &Saved, sections: &[Section]) -> Vec<Folder> {
    let is_whole = saved.filtered_folders().is_empty();
    let is_empty = |path: &Path| {
        let is_own =
            |section: &&Section| matches!(&section.key, SectionKey::Folder(own) if own == path);
        let is_added = || saved.folders.iter().any(|added| added == path);
        match sections.iter().find(is_own) {
            Some(section) => section.rows.is_empty(),
            None => is_whole && is_added(),
        }
    };
    let folder = |choice: FolderChoice| Folder {
        is_removable: is_empty(&choice.path),
        symbols_from: saved
            .symbols_from(&choice.path)
            .map(|on| on.display().to_string()),
        path: choice.path.display().to_string(),
        name: choice.name.to_string(),
        is_chosen: choice.is_chosen,
    };
    model::folder_choices(saved)
        .into_iter()
        .map(folder)
        .collect()
}
