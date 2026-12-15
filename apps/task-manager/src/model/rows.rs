use ui_kit_gpui::table::Disclosure;

use super::Model;
use super::filter::Kept;
use super::multi::section_of;
use crate::sample::Identity;
use crate::tree::VisibleRow;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Section {
    Group(u64),
    All,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RowKey {
    Header(Section),
    Process(Section, Identity),
}

impl RowKey {
    pub fn selector(self) -> String {
        let section = |s: Section| match s {
            Section::All => "all".to_owned(),
            Section::Group(g) => g.to_string(),
        };
        match self {
            RowKey::Header(s) => format!("section {}", section(s)),
            RowKey::Process(s, id) => format!("row {} {}", section(s), id.pid),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Row {
    Hint,
    Note,
    Header {
        section: Section,
        disclosure: Disclosure,
    },
    Process {
        section: Section,
        row: VisibleRow,
        dim: bool,
    },
}

fn disclosure(collapsed: bool) -> Disclosure {
    if collapsed {
        Disclosure::Collapsed
    } else {
        Disclosure::Expanded
    }
}

impl Model {
    pub(super) fn flatten(&self) -> Vec<Row> {
        let mut rows = Vec::with_capacity(self.tree.nodes.len() + 2 * self.groups.len() + 2);
        if self.groups.is_empty() {
            rows.push(Row::Hint);
        }
        let empty = Default::default();
        for (gi, (g, m)) in self.groups.iter().zip(&self.members).enumerate() {
            let section = Section::Group(g.id);
            rows.push(Row::Header {
                section,
                disclosure: disclosure(g.def.collapsed),
            });
            if g.def.collapsed {
                continue;
            }
            let shown = if self.filter.active() {
                self.group_shown(gi)
            } else {
                m.count
            };
            if shown == 0 {
                rows.push(Row::Note);
                continue;
            }
            let collapsed = self.group_collapsed.get(&g.id).unwrap_or(&empty);
            let visible = m.flatten(&self.tree, collapsed);
            let kept = self.filter.active().then(|| {
                Kept::new(
                    &self.filter.hits,
                    |i| m.contains(i),
                    |i| m.parent.get(&i).copied(),
                )
            });
            self.push_rows(&mut rows, section, visible, kept);
        }
        rows.push(Row::Header {
            section: Section::All,
            disclosure: disclosure(self.all_collapsed),
        });
        if !self.all_collapsed {
            let visible = self.tree.flatten(&self.collapsed);
            let kept = self
                .filter
                .active()
                .then(|| Kept::new(&self.filter.hits, |_| true, |i| self.tree.parent[i]));
            self.push_rows(&mut rows, Section::All, visible, kept);
        }
        rows
    }

    fn push_rows(
        &self,
        rows: &mut Vec<Row>,
        section: Section,
        visible: Vec<VisibleRow>,
        kept: Option<Kept>,
    ) {
        let make = |(row, dim)| Row::Process { section, row, dim };
        match kept {
            None => rows.extend(visible.into_iter().map(|row| make((row, false)))),
            Some(k) => rows.extend(k.apply(&self.filter.hits, visible).into_iter().map(make)),
        }
    }

    pub fn key_at(&self, index: usize) -> Option<RowKey> {
        match self.rows.get(index)? {
            Row::Hint | Row::Note => None,
            Row::Header { section, .. } => Some(RowKey::Header(*section)),
            Row::Process { section, row, .. } => {
                Some(RowKey::Process(*section, self.tree.nodes[row.node].id))
            }
        }
    }

    pub fn index_of(&self, key: RowKey) -> Option<usize> {
        (0..self.rows.len()).find(|&i| self.key_at(i) == Some(key))
    }

    pub(super) fn section_parent(&self, section: Section, node: usize) -> Option<usize> {
        match section {
            Section::All => self.tree.parent[node],
            Section::Group(id) => {
                let i = self.position(id)?;
                self.members[i].parent.get(&node).copied()
            }
        }
    }

    fn fallback(&self, key: RowKey) -> Option<usize> {
        let RowKey::Process(section, id) = key else {
            return None;
        };
        let mut node = self.tree.nodes.iter().position(|p| p.id == id)?;
        if let Section::Group(g) = section {
            let i = self.position(g)?;
            if !self.members[i].contains(node) {
                return None;
            }
        }
        while let Some(up) = self.section_parent(section, node) {
            let key = RowKey::Process(section, self.tree.nodes[up].id);
            if let Some(i) = self.index_of(key) {
                return Some(i);
            }
            node = up;
        }
        self.index_of(RowKey::Header(section))
    }

    pub(super) fn exists(&self, key: RowKey) -> bool {
        let section = match key {
            RowKey::Header(s) | RowKey::Process(s, _) => s,
        };
        let group = match section {
            Section::All => None,
            Section::Group(g) => match self.position(g) {
                Some(i) => Some(i),
                None => return false,
            },
        };
        let RowKey::Process(_, id) = key else {
            return true;
        };
        let Some(node) = self.tree.nodes.iter().position(|p| p.id == id) else {
            return false;
        };
        group.is_none_or(|i| self.members[i].contains(node))
    }

    fn nearest(&self, within: Option<Section>) -> Option<usize> {
        let at = self.selected_index.min(self.rows.len().checked_sub(1)?);
        (at..self.rows.len()).chain((0..at).rev()).find(|&i| {
            self.key_at(i)
                .is_some_and(|k| within.is_none_or(|s| section_of(k) == s))
        })
    }

    fn replacement(&self, key: RowKey, within: Option<Section>) -> Option<RowKey> {
        let first_process = || {
            self.rows.iter().position(|r| {
                matches!(r, Row::Process { section, .. } if within.is_none_or(|s| *section == s))
            })
        };
        let hidden = self.filter.active().then(first_process).flatten();
        let at = hidden
            .or_else(|| self.fallback(key))
            .or_else(|| self.nearest(within))?;
        self.key_at(at)
    }

    pub(super) fn reselect(&mut self) {
        if self.rows.is_empty() {
            self.selection.clear();
            return;
        }
        let multi = self
            .selection
            .iter()
            .any(|k| Some(k) != self.selection.focus());
        let within = multi.then(|| self.range_section()).flatten();
        let mut selection = std::mem::take(&mut self.selection);
        selection.prune(
            |k| self.exists(*k),
            |k| self.index_of(*k).is_some(),
            |k| self.replacement(*k, within),
        );
        self.selection = selection;
        let focus = self.selection.focus().copied();
        if let Some(i) = focus.and_then(|k| self.index_of(k)) {
            self.selected_index = i;
            return;
        }
        let kept = self.selection.iter().next().map(|k| section_of(*k));
        if let Some(i) = kept.and_then(|s| self.nearest(Some(s)))
            && let Some(key) = self.key_at(i)
        {
            self.selection.place_focus(key);
            self.selected_index = i;
        } else if let Some(i) = self.nearest(None) {
            self.select(i);
        }
    }
}
