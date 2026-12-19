use std::collections::HashSet;

use gpui::{Context, Entity, FocusHandle, ListAlignment, ListState, Window, px};
use ui_kit_gpui::selection::Glide;
use ui_kit_gpui::text_field::TextField;

use super::changes_ops::{DESCRIPTION_LINES, MESSAGE_LINES, commit_field};
use super::commit_box::message_placeholder;
use super::shell::{LIST_OVERDRAW, Pane, Shell};
use super::tabs::Tabs;
use crate::git::status::Entry;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Group {
    Conflicts,
    Staged,
    Changes,
    Untracked,
}

impl Group {
    pub const ALL: [Group; 4] = [
        Group::Conflicts,
        Group::Staged,
        Group::Changes,
        Group::Untracked,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Group::Conflicts => "Conflicts",
            Group::Staged => "Staged changes",
            Group::Changes => "Changes",
            Group::Untracked => "Untracked",
        }
    }

    pub fn holds(self, e: &Entry) -> bool {
        match self {
            Group::Conflicts => e.conflicted,
            Group::Staged => e.staged(),
            Group::Changes => e.unstaged(),
            Group::Untracked => e.untracked,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LeftMode {
    Repos,
    Branches,
    History,
    Changes,
    Files,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct RowKey {
    pub group: Group,
    pub path: String,
}

#[derive(Clone)]
pub enum ChangeRow {
    Header(Group, usize),
    Folder {
        group: Group,
        key: String,
        name: String,
        depth: usize,
        open: bool,
    },
    File(Group, Entry, usize),
}

pub struct Changes {
    pub mode: LeftMode,
    pub entries: Vec<Entry>,
    pub error: Option<String>,
    pub rows: Vec<ChangeRow>,
    pub collapsed: HashSet<Group>,
    pub collapsed_dirs: HashSet<String>,
    pub sel: Option<RowKey>,
    pub list: ListState,
    pub glide: Glide,
    pub focus: FocusHandle,
    pub summary: Entity<TextField>,
    pub body: Entity<TextField>,
    pub tabs: Tabs,
    pub reload: bool,
    pub loaded: bool,
}

impl Changes {
    pub fn new(cx: &mut Context<Shell>) -> Self {
        let field = commit_field;
        Changes {
            mode: LeftMode::Branches,
            entries: Vec::new(),
            error: None,
            rows: Vec::new(),
            collapsed: HashSet::new(),
            collapsed_dirs: HashSet::new(),
            sel: None,
            list: ListState::new(0, ListAlignment::Top, px(LIST_OVERDRAW)),
            glide: Glide::default(),
            focus: cx.focus_handle().tab_stop(true),
            summary: field(
                &message_placeholder(cx),
                "Commit message",
                MESSAGE_LINES,
                cx,
            ),
            body: field(
                "Description (optional)",
                "Commit description",
                DESCRIPTION_LINES,
                cx,
            ),
            tabs: Tabs::default(),
            reload: false,
            loaded: false,
        }
    }

    pub fn file_keys(&self) -> Vec<RowKey> {
        self.rows
            .iter()
            .filter_map(|r| match r {
                ChangeRow::File(group, e, _) => Some(RowKey {
                    group: *group,
                    path: e.path.clone(),
                }),
                ChangeRow::Header(..) | ChangeRow::Folder { .. } => None,
            })
            .collect()
    }

    pub fn entry(&self, key: &RowKey) -> Option<&Entry> {
        self.entries
            .iter()
            .find(|e| e.path == key.path && key.group.holds(e))
    }

    pub fn in_group(&self, group: Group) -> Vec<&Entry> {
        self.entries.iter().filter(|e| group.holds(e)).collect()
    }

    pub fn staged_count(&self) -> usize {
        self.in_group(Group::Staged).len()
    }

    pub fn row_of(&self, key: &RowKey) -> Option<usize> {
        self.rows.iter().position(|r| r.key() == *key)
    }
}

impl Shell {
    pub fn set_left_mode(&mut self, mode: LeftMode, window: &mut Window, cx: &mut Context<Self>) {
        let mode = self.plain_mode(mode);
        self.chrome.sidebar.visit(self.changes.mode, Some(mode));
        self.changes.tabs.mode_chosen = true;
        self.changes.mode = mode;
        match mode {
            LeftMode::Changes => {
                self.focus_work(window, cx);
                self.sync_left_to_tab(cx);
                if self.changes.tabs.list.is_empty() {
                    self.select_first_change(cx);
                }
            }
            LeftMode::History => {
                self.focus_work(window, cx);
                self.sync_left_to_tab(cx);
            }
            LeftMode::Files => {
                self.focus_work(window, cx);
                self.ensure_files(cx);
                self.sync_left_to_tab(cx);
            }
            LeftMode::Branches | LeftMode::Repos => {
                self.pane = Pane::Branches;
                window.focus(&self.focus, cx)
            }
        }
        self.persist_tabs(cx);
        cx.notify();
    }

    pub fn reset_changes(&mut self) {
        let c = &mut self.changes;
        c.entries.clear();
        c.error = None;
        c.rows.clear();
        c.list.reset(0);
        c.glide = Glide::default();
        c.sel = None;
        c.tabs = Tabs::default();
        c.loaded = false;
    }

    pub fn apply_entries(&mut self, entries: Vec<Entry>, cx: &mut Context<Self>) {
        let before = self.changes.keys();
        let old_at = self
            .changes
            .sel
            .as_ref()
            .and_then(|k| before.iter().position(|x| x == k));
        let first_load = !self.changes.loaded;
        self.set_entries(entries);
        let keys = self.changes.keys();
        self.changes.sel = match self.changes.sel.take() {
            Some(k) if self.changes.row_of(&k).is_some() => Some(k),
            Some(k) => keys
                .iter()
                .find(|x| x.path == k.path)
                .or_else(|| old_at.and_then(|i| keys.get(i.min(keys.len().saturating_sub(1)))))
                .cloned(),
            None => self.first_shown_change(),
        };
        self.follow_entries(cx);
        if std::mem::take(&mut self.changes.reload) {
            self.reload_tabs(cx);
        }
        if first_load {
            self.open_first_change(cx);
        }
        cx.notify();
    }

    pub fn toggle_group(&mut self, group: Group, cx: &mut Context<Self>) {
        if !self.changes.collapsed.remove(&group) {
            self.changes.collapsed.insert(group);
        }
        self.changes.rebuild();
        cx.notify();
    }

    pub fn step_change(&mut self, delta: isize, cx: &mut Context<Self>) {
        let keys = self.changes.keys();
        let Some(last) = keys.len().checked_sub(1) else {
            return;
        };
        let at = self
            .changes
            .sel
            .as_ref()
            .and_then(|k| keys.iter().position(|x| x == k));
        let next = match (at, delta) {
            (None, d) if d < 0 => last,
            (None, _) => 0,
            (Some(i), d) => (i as isize + d).clamp(0, last as isize) as usize,
        };
        self.select_change(keys[next].clone(), cx);
    }
}
