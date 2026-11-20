use std::cmp::Reverse;
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;

use super::modes::sort_children;
use super::{AppState, Children, DELETE_HANDOFF_TIME, MARK_TIME, SortMode};
use crate::ops;
use crate::tree::{NodeId, Tree};
use ui_kit_gpui::motion::ease;

pub(super) fn inside_any(tree: &Tree, set: &HashSet<NodeId>, id: NodeId) -> bool {
    let mut cur = tree.get(id).parent;
    while let Some(p) = cur {
        if set.contains(&p) {
            return true;
        }
        cur = tree.get(p).parent;
    }
    false
}

impl AppState {
    pub fn sort_mode(&self, folder: NodeId) -> SortMode {
        self.sort.get(&folder).copied().unwrap_or_default()
    }

    pub fn children(&self, folder: NodeId) -> Children<'_> {
        let tree = self.tree.as_ref().expect("children() needs a tree");
        let mode = self.sort_mode(folder);
        let ids = &tree.get(folder).children;
        if mode == SortMode::Size {
            return Children::Tree(ids);
        }
        if let Some((cached, sorted)) = self.sorted.borrow().get(&folder)
            && *cached == mode
        {
            return Children::Sorted(sorted.clone());
        }
        let sorted: Rc<[NodeId]> = sort_children(tree, ids, mode).into();
        self.sorted
            .borrow_mut()
            .insert(folder, (mode, sorted.clone()));
        Children::Sorted(sorted)
    }

    pub fn mark_progress(&self, id: NodeId) -> f32 {
        let settled = self
            .mark_times
            .get(&id)
            .map_or(1.0, |&at| ease(self.now - at, MARK_TIME));
        if self.marked.contains(&id) {
            settled
        } else {
            1.0 - settled
        }
    }

    pub fn focused(&self) -> Option<NodeId> {
        self.selection.last().copied()
    }

    pub fn target(&self) -> NodeId {
        self.focused().unwrap_or(self.view_root)
    }

    pub fn focus_col(&self) -> usize {
        self.selection.len().saturating_sub(1)
    }

    pub fn column_parent(&self, col: usize) -> NodeId {
        if col == 0 {
            self.view_root
        } else {
            self.selection[col - 1]
        }
    }

    pub fn column_parents(&self) -> Vec<NodeId> {
        let Some(tree) = &self.tree else {
            return Vec::new();
        };
        let mut parents = vec![self.view_root];
        for &s in &self.selection {
            if tree.get(s).is_dir {
                parents.push(s);
            } else {
                break;
            }
        }
        parents
    }

    pub fn marked_sorted(&self) -> Vec<NodeId> {
        let Some(tree) = &self.tree else {
            return Vec::new();
        };
        let mut marked: Vec<NodeId> = self.marked.iter().copied().collect();
        marked.sort_by_key(|&m| Reverse(tree.get(m).size));
        marked
    }

    pub fn marked_total(&self) -> u64 {
        let Some(tree) = &self.tree else { return 0 };
        self.marked
            .iter()
            .filter(|&&m| !inside_any(tree, &self.marked, m))
            .map(|&m| tree.get(m).size)
            .sum()
    }

    pub fn pending_total(&self) -> u64 {
        match (&self.pending_delete, &self.tree) {
            (Some(p), Some(tree)) => p.items.iter().map(|&i| tree.get(i).size).sum(),
            _ => 0,
        }
    }

    pub fn pending_risky(&self) -> Vec<PathBuf> {
        match (&self.pending_delete, &self.tree) {
            (Some(p), Some(tree)) => p
                .items
                .iter()
                .map(|&i| tree.path(i))
                .filter(|p| ops::is_risky(p))
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn can_confirm(&self) -> bool {
        self.pending_delete
            .as_ref()
            .is_some_and(|p| p.confirm_risky || self.pending_risky().is_empty())
    }

    pub fn result_alpha(&self) -> f32 {
        let Some(view) = &self.delete_view else {
            return 1.0;
        };
        match view.handoff_elapsed(self.now) {
            None => 0.0,
            Some(t) if t < DELETE_HANDOFF_TIME => 0.0,
            Some(t) => ease(t - DELETE_HANDOFF_TIME, DELETE_HANDOFF_TIME),
        }
    }

    pub fn progress_opacity(&self) -> Option<f32> {
        let view = self.delete_view.as_ref()?;
        if self.result_alpha() > 0.0 {
            return None;
        }
        Some(
            view.handoff_elapsed(self.now)
                .map_or(1.0, |t| 1.0 - ease(t, DELETE_HANDOFF_TIME)),
        )
    }

    pub fn keys_blocked(&self) -> bool {
        self.pending_delete.is_some()
    }
}
