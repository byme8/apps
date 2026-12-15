use gpui::{Context, Window};
use ui_kit_gpui::selection::Gesture;
use ui_kit_gpui::table::Disclosure;

use super::branches::ALL_KEY;
use super::changes::LeftMode;
use super::shell::{Pane, Shell, View};
use crate::git::log::LogScope;

impl Shell {
    fn leaf_keys(&self) -> Vec<String> {
        self.branch_rows
            .iter()
            .filter(|r| r.leaf.is_some())
            .map(|r| r.key.clone())
            .collect()
    }

    pub fn click_branch(
        &mut self,
        key: &str,
        gesture: Gesture,
        clicks: usize,
        cx: &mut Context<Self>,
    ) {
        let key = key.to_string();
        let leaf = self
            .branch_rows
            .iter()
            .any(|r| r.key == key && r.leaf.is_some());
        match gesture {
            Gesture::Toggle if leaf => {
                self.branch_sel.toggle(&self.leaf_keys(), &key);
            }
            Gesture::Extend if leaf => {
                self.branch_sel.extend_to(&self.leaf_keys(), &key);
            }
            _ => {
                self.branch_sel.set_focus(key.clone());
                let folder = self
                    .branch_rows
                    .iter()
                    .any(|r| r.key == key && r.disclosure != Disclosure::Leaf);
                if folder && clicks == 2 {
                    self.toggle_folder(&key, cx);
                } else {
                    self.activate_branch(&key, cx);
                }
            }
        }
        cx.notify();
    }

    fn branch_keys_live(&self, window: &Window) -> bool {
        self.keys_live(window)
            && self.pane == Pane::Branches
            && self.changes.mode == LeftMode::Branches
            && !self.chrome.sidebar.folders
            && self.repo.is_some()
    }

    pub fn extend_branches(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.branch_keys_live(window) {
            cx.propagate();
            return;
        }
        let keys = self.leaf_keys();
        let focus = self.branch_sel.focus().cloned();
        let on_leaf = focus.as_ref().is_some_and(|f| keys.contains(f));
        let row = focus.and_then(|k| self.branch_rows.iter().position(|r| r.key == k));
        let moved = match row {
            Some(row) if !on_leaf => self
                .adjacent_leaf(row, delta)
                .is_some_and(|key| self.branch_sel.extend_to(&keys, &key)),
            _ => self.branch_sel.extend_by(&keys, delta),
        };
        if moved {
            let focus = self.branch_sel.focus().cloned();
            if let Some(i) = focus.and_then(|k| self.branch_rows.iter().position(|r| r.key == k)) {
                self.branch_list.scroll_to_reveal_item(i);
            }
            cx.notify();
        }
    }

    fn adjacent_leaf(&self, row: usize, delta: isize) -> Option<String> {
        let rows = &self.branch_rows;
        let found = if delta > 0 {
            rows.iter().skip(row + 1).find(|r| r.leaf.is_some())
        } else {
            rows[..row].iter().rev().find(|r| r.leaf.is_some())
        };
        found.map(|r| r.key.clone())
    }

    pub fn toggle_focused_branch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.branch_keys_live(window) {
            cx.propagate();
            return;
        }
        if let Some(key) = self.branch_sel.focus().cloned()
            && self.branch_sel.toggle(&self.leaf_keys(), &key)
        {
            cx.notify();
        }
    }

    pub fn toggle_folder(&mut self, key: &str, cx: &mut Context<Self>) {
        if !self.collapsed.remove(key) {
            self.collapsed.insert(key.to_string());
        }
        self.save_collapsed(cx);
        self.update_branch_rows(cx);
    }

    pub fn activate_branch(&mut self, key: &str, cx: &mut Context<Self>) {
        let scope = if key == ALL_KEY {
            LogScope::All
        } else if let Some(leaf) = self
            .branch_rows
            .iter()
            .find(|r| r.key == key)
            .and_then(|r| r.leaf.as_ref())
        {
            LogScope::Revs(vec![leaf.rev.clone()])
        } else {
            return;
        };
        self.view = View::Log;
        if self.scope_key != key {
            self.scope_key = key.to_string();
            self.load_log(scope, cx);
        }
    }
}
