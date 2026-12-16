use gpui::{Context, Window};

use super::shell::Shell;
use super::start_tree::Row;

impl Shell {
    pub fn start_tree_live(&self) -> bool {
        self.repo.is_none() && self.workspace.is_none()
    }

    pub fn start_selected(&self, row: &Row) -> bool {
        match (row, &self.start.sel_folder) {
            (Row::Folder { key, .. }, Some(sel)) => key == sel,
            (Row::Leaf { index, .. }, None) => *index == self.start_sel,
            _ => false,
        }
    }

    fn start_cursor(&self, rows: &[Row]) -> Option<usize> {
        rows.iter().position(|r| self.start_selected(r))
    }

    pub fn start_select(&mut self, row: &Row) {
        match row {
            Row::Folder { key, .. } => self.start.sel_folder = Some(key.clone()),
            Row::Leaf { index, .. } => {
                self.start.sel_folder = None;
                self.start_sel = *index;
            }
        }
    }

    pub fn start_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        if !self.start_tree_live() {
            let Some(last) = self.recent.len().checked_sub(1) else {
                return;
            };
            let to = (self.start_sel as isize).saturating_add(delta);
            self.start_sel = to.clamp(0, last as isize) as usize;
            cx.notify();
            return;
        }
        let rows = self.start_rows(cx);
        let Some(last) = rows.len().checked_sub(1) else {
            return;
        };
        let at = self.start_cursor(&rows).unwrap_or(0);
        let to = (at as isize).saturating_add(delta).clamp(0, last as isize) as usize;
        self.start_select(&rows[to]);
        cx.notify();
    }

    pub fn start_expand(&mut self, cx: &mut Context<Self>) {
        let rows = self.start_rows(cx);
        let Some(at) = self.start_cursor(&rows) else {
            return;
        };
        if let Row::Folder {
            key, open, depth, ..
        } = &rows[at]
        {
            if !open {
                self.start.closed.remove(key);
            } else if let Some(next) = rows.get(at + 1).filter(|r| r.depth() > *depth) {
                self.start_select(next);
            }
            cx.notify();
        }
    }

    pub fn start_collapse(&mut self, cx: &mut Context<Self>) {
        let rows = self.start_rows(cx);
        let Some(at) = self.start_cursor(&rows) else {
            return;
        };
        let searching = !self.start_query(cx).trim().is_empty();
        if let Row::Folder {
            key, open: true, ..
        } = &rows[at]
            && !searching
        {
            self.start.closed.insert(key.clone());
        } else if let Some(parent) = rows[at].parent() {
            self.start.sel_folder = Some(parent.to_owned());
        }
        cx.notify();
    }

    pub fn toggle_start_folder(&mut self, key: &str, cx: &mut Context<Self>) {
        if !self.start.closed.remove(key) {
            self.start.closed.insert(key.to_owned());
        }
        let rows = self.start_rows(cx);
        if self.start_cursor(&rows).is_none() {
            self.start.sel_folder = Some(key.to_owned());
        }
        cx.notify();
    }

    pub fn start_activate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self.start_rows(cx);
        match self.start_cursor(&rows).map(|at| &rows[at]) {
            Some(Row::Leaf { index, .. }) => self.choose_recent(*index, window, cx),
            Some(Row::Folder { key, .. }) => {
                let key = key.clone();
                self.toggle_start_folder(&key, cx);
            }
            None => {}
        }
    }
}
