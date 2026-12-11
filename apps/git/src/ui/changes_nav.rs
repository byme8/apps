use gpui::Context;

use super::changes::{ChangeRow, Changes, LeftMode, RowKey};
use super::shell::Shell;

impl ChangeRow {
    pub fn key(&self) -> RowKey {
        match self {
            ChangeRow::Header(group, _) => RowKey {
                group: *group,
                path: String::new(),
            },
            ChangeRow::Folder { group, key, .. } => RowKey {
                group: *group,
                path: key
                    .split_once(':')
                    .map_or(key.as_str(), |(_, p)| p)
                    .to_string(),
            },
            ChangeRow::File(group, e, _) => RowKey {
                group: *group,
                path: e.path.clone(),
            },
        }
    }

    fn depth(&self) -> isize {
        match self {
            ChangeRow::Header(..) => -1,
            ChangeRow::Folder { depth, .. } | ChangeRow::File(_, _, depth) => *depth as isize,
        }
    }

    fn open(&self, changes: &Changes) -> Option<bool> {
        match self {
            ChangeRow::Header(group, _) => Some(!changes.collapsed.contains(group)),
            ChangeRow::Folder { open, .. } => Some(*open),
            ChangeRow::File(..) => None,
        }
    }
}

impl Changes {
    pub fn keys(&self) -> Vec<RowKey> {
        self.rows.iter().map(ChangeRow::key).collect()
    }
}

impl Shell {
    pub fn change_page(&self) -> isize {
        let height = f32::from(self.changes.list.viewport_bounds().size.height);
        ((height / ui_kit_gpui::columns::ROW_HEIGHT).floor() as isize).max(1)
    }

    pub fn first_shown_change(&self) -> Option<RowKey> {
        (self.changes.mode == LeftMode::Changes)
            .then(|| self.changes.file_keys().into_iter().next())
            .flatten()
    }

    pub fn select_first_change(&mut self, cx: &mut Context<Self>) {
        if self.changes.sel.is_none()
            && let Some(key) = self.first_shown_change()
        {
            self.select_change(key, cx);
        }
    }

    pub fn open_first_change(&mut self, cx: &mut Context<Self>) {
        let c = &self.changes;
        if c.mode != LeftMode::Changes || !c.tabs.list.is_empty() || !c.tabs.restored {
            return;
        }
        let sel = c.sel.clone().filter(|k| c.entry(k).is_some());
        if let Some(key) = sel.or_else(|| self.first_shown_change()) {
            self.select_change(key, cx);
        }
    }

    fn toggle_row(&mut self, row: &ChangeRow, cx: &mut Context<Self>) {
        match row {
            ChangeRow::Header(group, _) => self.toggle_group(*group, cx),
            ChangeRow::Folder { key, .. } => self.toggle_change_dir(key.clone(), cx),
            ChangeRow::File(..) => {}
        }
    }

    pub fn expand_change(&mut self, open: bool, cx: &mut Context<Self>) {
        let Some(at) = self
            .changes
            .sel
            .as_ref()
            .and_then(|k| self.changes.row_of(k))
        else {
            return;
        };
        let row = self.changes.rows[at].clone();
        match (open, row.open(&self.changes)) {
            (true, Some(false)) | (false, Some(true)) => self.toggle_row(&row, cx),
            (true, Some(true)) => {
                if let Some(child) = self
                    .changes
                    .rows
                    .get(at + 1)
                    .filter(|c| c.depth() > row.depth())
                {
                    self.select_change(child.key(), cx);
                }
            }
            (false, _) => {
                let parent = self.changes.rows[..at]
                    .iter()
                    .rposition(|p| p.depth() < row.depth());
                if let Some(p) = parent {
                    self.select_change(self.changes.rows[p].key(), cx);
                }
            }
            (true, None) => {}
        }
    }
}
