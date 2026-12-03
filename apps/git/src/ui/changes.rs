use std::collections::HashSet;

use gpui::{AppContext, Context, Entity, FocusHandle, ListAlignment, ListState, Window, px};
use ui_kit_gpui::selection::Glide;
use ui_kit_gpui::text_field::TextField;

use super::changes_ops::{DESCRIPTION_LINES, MESSAGE_LINES, commit_field};
use super::compare::FileDiffPane;
use super::shell::{LIST_OVERDRAW, Shell};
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
    Branches,
    Changes,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RowKey {
    pub group: Group,
    pub path: String,
}

#[derive(Clone)]
pub enum ChangeRow {
    Header(Group, usize),
    File(Group, Entry),
}

pub struct Changes {
    pub mode: LeftMode,
    pub entries: Vec<Entry>,
    pub rows: Vec<ChangeRow>,
    pub collapsed: HashSet<Group>,
    pub sel: Option<RowKey>,
    pub shown: Option<(RowKey, Entry)>,
    pub list: ListState,
    pub glide: Glide,
    pub focus: FocusHandle,
    pub summary: Entity<TextField>,
    pub body: Entity<TextField>,
    pub diff: Option<Entity<FileDiffPane>>,
    pub reload: bool,
    pub loaded: bool,
}

impl Changes {
    pub fn new(cx: &mut Context<Shell>) -> Self {
        let field = commit_field;
        Changes {
            mode: LeftMode::Branches,
            entries: Vec::new(),
            rows: Vec::new(),
            collapsed: HashSet::new(),
            sel: None,
            shown: None,
            list: ListState::new(0, ListAlignment::Top, px(LIST_OVERDRAW)),
            glide: Glide::default(),
            focus: cx.focus_handle(),
            summary: field(
                "Message (Ctrl+Enter to commit)",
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
            diff: None,
            reload: false,
            loaded: false,
        }
    }

    pub fn file_keys(&self) -> Vec<RowKey> {
        self.rows
            .iter()
            .filter_map(|r| match r {
                ChangeRow::File(group, e) => Some(RowKey {
                    group: *group,
                    path: e.path.clone(),
                }),
                ChangeRow::Header(..) => None,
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

    fn rebuild(&mut self) {
        let mut rows = Vec::new();
        for group in Group::ALL {
            let members = self.in_group(group);
            if members.is_empty() {
                continue;
            }
            rows.push(ChangeRow::Header(group, members.len()));
            if !self.collapsed.contains(&group) {
                rows.extend(
                    members
                        .into_iter()
                        .map(|e| ChangeRow::File(group, e.clone())),
                );
            }
        }
        self.rows = rows;
        self.list.reset(self.rows.len());
        self.glide = Glide::default();
    }

    pub fn row_of(&self, key: &RowKey) -> Option<usize> {
        self.rows.iter().position(
            |r| matches!(r, ChangeRow::File(g, e) if *g == key.group && e.path == key.path),
        )
    }
}

impl Shell {
    pub fn set_left_mode(&mut self, mode: LeftMode, window: &mut Window, cx: &mut Context<Self>) {
        self.changes.mode = mode;
        match mode {
            LeftMode::Changes => window.focus(&self.changes.focus, cx),
            LeftMode::Branches => window.focus(&self.focus, cx),
        }
        cx.notify();
    }

    pub fn reset_changes(&mut self) {
        let c = &mut self.changes;
        c.entries.clear();
        c.rows.clear();
        c.list.reset(0);
        c.glide = Glide::default();
        c.sel = None;
        c.shown = None;
        c.diff = None;
        c.loaded = false;
    }

    pub fn ensure_changes_diff(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let (None, Some(repo)) = (&self.changes.diff, self.repo.clone()) {
            self.changes.diff = Some(cx.new(|cx| FileDiffPane::new(repo, window, cx)));
            self.changes.shown = None;
            self.show_change_diff(cx);
        }
    }

    pub fn apply_entries(&mut self, entries: Vec<Entry>, cx: &mut Context<Self>) {
        let before = self.changes.file_keys();
        let old_at = self
            .changes
            .sel
            .as_ref()
            .and_then(|k| before.iter().position(|x| x == k));
        self.changes.entries = entries;
        self.changes.loaded = true;
        self.changes.rebuild();
        let keys = self.changes.file_keys();
        self.changes.sel = match self.changes.sel.take() {
            Some(k) if keys.contains(&k) => Some(k),
            Some(k) => keys
                .iter()
                .find(|x| x.path == k.path)
                .or_else(|| old_at.and_then(|i| keys.get(i.min(keys.len().saturating_sub(1)))))
                .cloned(),
            None => None,
        };
        self.show_change_diff(cx);
        cx.notify();
    }

    pub fn toggle_group(&mut self, group: Group, cx: &mut Context<Self>) {
        if !self.changes.collapsed.remove(&group) {
            self.changes.collapsed.insert(group);
        }
        self.changes.rebuild();
        cx.notify();
    }

    pub fn select_change(&mut self, key: RowKey, cx: &mut Context<Self>) {
        if let Some(i) = self.changes.row_of(&key) {
            self.changes.list.scroll_to_reveal_item(i);
        }
        self.changes.sel = Some(key);
        self.show_change_diff(cx);
        cx.notify();
    }

    pub fn step_change(&mut self, delta: isize, cx: &mut Context<Self>) {
        let keys = self.changes.file_keys();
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
