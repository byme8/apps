use std::collections::{HashMap, HashSet};

use ui_kit_gpui::selection::{Gesture, RowMark};

use super::filter::Kept;
use super::{Model, Row, RowKey, Section};
use crate::sample::Identity;

pub(super) fn section_of(key: RowKey) -> Section {
    match key {
        RowKey::Header(s) | RowKey::Process(s, _) => s,
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Hidden {
    pub filtered: usize,
    pub collapsed: usize,
}

impl Model {
    pub fn hidden(&self, ids: impl IntoIterator<Item = Identity>) -> Hidden {
        let shown: HashSet<Identity> = self
            .rows
            .iter()
            .filter_map(|r| match r {
                Row::Process { row, .. } => Some(self.tree.nodes[row.node].id),
                _ => None,
            })
            .collect();
        let node: HashMap<Identity, usize> = self
            .tree
            .nodes
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id, i))
            .collect();
        let kept = self
            .filter
            .active()
            .then(|| Kept::new(&self.filter.hits, |_| true, |i| self.tree.parent[i]));
        let mut hidden = Hidden::default();
        for id in ids.into_iter().filter(|id| !shown.contains(id)) {
            let filtered = kept
                .as_ref()
                .zip(node.get(&id))
                .is_some_and(|(k, &n)| !k.keeps(n));
            if filtered {
                hidden.filtered += 1;
            } else {
                hidden.collapsed += 1;
            }
        }
        hidden
    }

    pub(super) fn range_section(&self) -> Option<Section> {
        let key = self.selection.anchor().or(self.selection.focus())?;
        Some(section_of(*key))
    }

    pub fn range_keys(&self) -> Vec<RowKey> {
        let Some(section) = self.range_section() else {
            return Vec::new();
        };
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, r)| matches!(r, Row::Process { section: s, .. } if *s == section))
            .filter_map(|(i, _)| self.key_at(i))
            .collect()
    }

    fn refocus(&mut self) {
        if let Some(i) = self.selection.focus().and_then(|k| self.index_of(*k)) {
            self.selected_index = i;
        }
    }

    pub fn extend_by(&mut self, delta: isize) {
        let header = matches!(self.selection.focus(), Some(RowKey::Header(_)));
        if header && delta < 0 {
            return;
        }
        let keys = self.range_keys();
        if self.selection.extend_by(&keys, delta) {
            self.refocus();
        }
    }

    pub fn extend_to_edge(&mut self, last: bool) {
        let keys = self.range_keys();
        let edge = if last { keys.last() } else { keys.first() };
        if let Some(target) = edge.copied()
            && self.selection.extend_to(&keys, &target)
        {
            self.refocus();
        }
    }

    pub fn select_all(&mut self) {
        let keys = self.range_keys();
        if self.selection.select_all(&keys) {
            self.refocus();
        }
    }

    fn toggle_key(&mut self, keys: &[RowKey], key: RowKey) -> bool {
        if !keys.contains(&key) {
            return false;
        }
        let section = self.range_section();
        self.selection
            .retain(|k| matches!(k, RowKey::Process(s, _) if Some(*s) == section));
        self.selection.toggle(keys, &key)
    }

    pub fn toggle_focused(&mut self) {
        let keys = self.range_keys();
        if let Some(key) = self.selection.focus().copied()
            && self.toggle_key(&keys, key)
        {
            self.refocus();
        }
    }

    pub fn click(&mut self, index: usize, gesture: Gesture) {
        let Some(key) = self.key_at(index) else {
            return;
        };
        let keys = self.range_keys();
        let done = match gesture {
            Gesture::Focus => false,
            Gesture::Toggle => self.toggle_key(&keys, key),
            Gesture::Extend => {
                let clamped = if keys.contains(&key) {
                    Some(key)
                } else if keys.first().and_then(|k| self.index_of(*k)) > Some(index) {
                    keys.first().copied()
                } else {
                    keys.last().copied()
                };
                clamped.is_some_and(|k| self.selection.extend_to(&keys, &k))
            }
        };
        if done {
            self.refocus();
        } else if gesture != Gesture::Toggle {
            self.select(index);
        }
    }

    pub fn mark(&self, index: usize) -> RowMark {
        self.key_at(index)
            .map_or(RowMark::Plain, |k| self.selection.mark(&k))
    }

    pub fn mark_if(&self, index: usize, focused: bool) -> RowMark {
        if focused {
            self.mark(index)
        } else {
            RowMark::Plain
        }
    }

    pub fn is_selected(&self, key: RowKey) -> bool {
        self.selection.contains(&key)
    }

    pub fn any_selected(&self) -> Option<RowKey> {
        self.selection.iter().next().copied()
    }

    pub fn selected_processes(&self) -> Vec<Identity> {
        self.selection
            .iter()
            .filter_map(|k| match k {
                RowKey::Process(_, id) => Some(*id),
                RowKey::Header(_) => None,
            })
            .collect()
    }
}
