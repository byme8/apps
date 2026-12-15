use gpui::{Bounds, px, size};

use super::harness::{App, inside};
use crate::state::SortMode;
use crate::tree::NodeId;

#[derive(Debug, PartialEq)]
pub(super) struct Shown {
    pub(super) bytes: u64,
    pub(super) total_bytes: u64,
    pub(super) done: usize,
    pub(super) total: usize,
}

impl App<'_> {
    pub(super) fn columns(&mut self) -> Vec<Vec<String>> {
        self.state(|s| {
            let tree = s.tree.as_ref().unwrap();
            s.column_parents()
                .into_iter()
                .map(|parent| {
                    s.children(parent)
                        .iter()
                        .map(|&id| tree.get(id).name.clone())
                        .collect()
                })
                .collect()
        })
    }

    pub(super) fn names(&mut self, column: usize) -> Vec<String> {
        self.columns().swap_remove(column)
    }

    pub(super) fn selection(&mut self) -> Vec<Option<String>> {
        self.state(|s| {
            let tree = s.tree.as_ref().unwrap();
            (0..s.column_parents().len())
                .map(|i| s.selection.get(i).map(|&id| tree.get(id).name.clone()))
                .collect()
        })
    }

    pub(super) fn cursor(&mut self) -> String {
        self.selection().pop().flatten().unwrap()
    }

    pub(super) fn assert_cursor_on_screen(&mut self, column: usize) {
        let name = self.cursor();
        let row = self
            .bounds(&format!("row {name}"))
            .unwrap_or_else(|| panic!("the cursor row {name} is not rendered"));
        let column_bounds = self.inspected("column")[column];
        let header = px(ui_kit_gpui::columns::HEADER_HEIGHT);
        let viewport = Bounds::new(
            column_bounds.origin + gpui::point(px(0.0), header),
            size(column_bounds.size.width, column_bounds.size.height - header),
        );
        assert!(
            inside(row, viewport),
            "the cursor row {name} {row:?} is outside the column viewport {viewport:?}"
        );
    }

    pub(super) fn marked(&mut self) -> Vec<String> {
        self.state(|s| {
            let tree = s.tree.as_ref().unwrap();
            s.column_parents()
                .into_iter()
                .flat_map(|parent| s.children(parent).to_vec())
                .filter(|id| s.marked.contains(id))
                .map(|id: NodeId| tree.get(id).name.clone())
                .collect()
        })
    }

    pub(super) fn sort(&mut self, column: usize) -> SortMode {
        self.state(|s| s.sort_mode(s.column_parents()[column]))
    }

    pub(super) fn dialog(&mut self) -> Option<(usize, bool)> {
        let pending = self.state(|s| {
            s.pending_delete
                .as_ref()
                .map(|p| (p.items.len(), p.permanent))
        });
        assert_eq!(
            pending.is_some(),
            self.bounds("confirm go").is_some(),
            "the rendered dialog disagrees with the pending delete {pending:?}"
        );
        pending
    }

    pub(super) fn progress(&mut self) -> Option<Shown> {
        let shown = self.read(|view| {
            let s = &view.state;
            let (delete, _) = s.delete_view.as_ref().zip(s.progress_opacity())?;
            let p = delete.progress;
            Some(Shown {
                bytes: delete.shown(view.now()).1,
                total_bytes: p.total_bytes,
                done: p.done,
                total: p.total,
            })
        });
        assert_eq!(
            shown.is_some(),
            self.bounds("delete progress").is_some(),
            "the rendered progress label disagrees with the delete view {shown:?}"
        );
        shown
    }

    pub(super) fn freed(&mut self) -> Option<u64> {
        let freed = self.state(|s| (s.freed > 0 && s.result_alpha() > 0.0).then_some(s.freed));
        assert_eq!(
            freed.is_some(),
            self.bounds("freed").is_some(),
            "the rendered freed label disagrees with the state {freed:?}"
        );
        freed
    }

    pub(super) fn error_count(&mut self) -> usize {
        let n = self.state(|s| s.errors.len());
        assert_eq!(
            n > 0,
            self.bounds("status errors").is_some(),
            "the rendered error count disagrees with {n} errors"
        );
        n
    }

    pub(super) fn status(&mut self) -> String {
        self.state(|s| s.status.clone())
    }

    pub(super) fn confirm_with_keyboard(&mut self) {
        self.press("tab space");
    }
}

pub(super) fn picked(names: &[&str]) -> Vec<Option<String>> {
    let name = |name: &&str| (!name.is_empty()).then(|| name.to_string());
    names.iter().map(name).collect()
}
