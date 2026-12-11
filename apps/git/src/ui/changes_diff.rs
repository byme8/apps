use gpui::Context;

use super::changes::{Group, RowKey};
use super::compare::Source;
use super::shell::Shell;
use super::tabs::{EditorTab, TabKey};
use super::tabs_open::is_dirty;
use crate::git::status::Entry;

const FOLLOW: [Group; 4] = [
    Group::Changes,
    Group::Untracked,
    Group::Conflicts,
    Group::Staged,
];

pub(super) fn sources(key: &RowKey, e: &Entry) -> (Source, Source, &'static str) {
    let path = e.path.clone();
    let head = |path: String| Source::Rev {
        rev: "HEAD".into(),
        path,
    };
    match key.group {
        Group::Staged => (
            head(e.old_path.clone().unwrap_or_else(|| path.clone())),
            Source::Index(path),
            "HEAD → index",
        ),
        Group::Changes => (
            Source::Index(path.clone()),
            Source::Work(path),
            "Index → working tree",
        ),
        Group::Untracked => (
            Source::Empty,
            Source::Work(path),
            "Untracked → working tree",
        ),
        Group::Conflicts => (
            head(path.clone()),
            Source::Work(path),
            "HEAD → working tree",
        ),
    }
}

pub fn group_name(group: Group) -> &'static str {
    match group {
        Group::Conflicts => "conflicts",
        Group::Staged => "staged",
        Group::Changes => "changes",
        Group::Untracked => "untracked",
    }
}

pub fn group_named(name: &str) -> Option<Group> {
    Group::ALL.into_iter().find(|g| group_name(*g) == name)
}

impl Shell {
    pub(super) fn set_entries(&mut self, entries: Vec<Entry>) {
        self.changes.entries = entries;
        self.changes.loaded = true;
        self.changes.rebuild();
    }

    pub(super) fn follow_entries(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone().filter(|_| self.changes.error.is_none()) else {
            return;
        };
        let app: &gpui::App = cx;
        let dirty = |t: &EditorTab| is_dirty(t, app);
        let mut gone = Vec::new();
        let mut moved = Vec::new();
        for tab in &self.changes.tabs.list {
            let TabKey::Diff(key) = &tab.key else {
                continue;
            };
            if self.changes.entry(key).is_some() {
                continue;
            }
            let path = key.path.clone();
            let to = FOLLOW
                .into_iter()
                .map(|group| RowKey {
                    group,
                    path: path.clone(),
                })
                .find(|k| self.changes.entry(k).is_some());
            match to {
                Some(k) => moved.push((tab.key.clone(), TabKey::Diff(k))),
                None if repo.join(&path).is_file() => {
                    moved.push((tab.key.clone(), TabKey::File(path)))
                }
                None if dirty(tab) => {}
                None => gone.push(tab.key.clone()),
            }
        }
        if moved.is_empty() && gone.is_empty() {
            return;
        }
        for (from, to) in moved {
            if let Some(i) = self.changes.tabs.find(&from) {
                self.changes.tabs.rekey(i, to, dirty);
            }
        }
        self.changes.tabs.remove(&gone);
        self.tab_changed(cx);
    }

    pub fn select_change(&mut self, key: RowKey, cx: &mut Context<Self>) {
        if let Some(i) = self.changes.row_of(&key) {
            self.changes.list.scroll_to_reveal_item(i);
        }
        self.changes.sel = Some(key.clone());
        if self.changes.entry(&key).is_some() {
            self.open_tab(TabKey::Diff(key), true, cx);
        }
        cx.notify();
    }
}
