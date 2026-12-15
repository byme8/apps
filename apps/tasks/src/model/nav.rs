use ui_kit_gpui::table::Disclosure;

use super::{Model, Row, RowKey, Section};

impl Model {
    pub fn select(&mut self, index: usize) {
        if let Some(key) = self.key_at(index) {
            self.selected_index = index;
            self.selection.set_focus(key);
        }
    }

    pub fn selected_index(&self) -> Option<usize> {
        self.selection.focus().map(|_| self.selected_index)
    }

    pub fn select_first(&mut self) {
        if let Some(i) = (0..self.rows.len()).find(|&i| self.key_at(i).is_some()) {
            self.select(i);
        }
    }

    pub fn select_last(&mut self) {
        if let Some(i) = (0..self.rows.len())
            .rev()
            .find(|&i| self.key_at(i).is_some())
        {
            self.select(i);
        }
    }

    pub fn move_by(&mut self, delta: isize) {
        if self.rows.is_empty() || delta == 0 {
            return;
        }
        let last = self.rows.len() as isize - 1;
        let at = (self.selected_index as isize + delta).clamp(0, last);
        let step = delta.signum();
        let selectable = |i: &isize| self.key_at(*i as usize).is_some();
        let ahead = std::iter::successors(Some(at), |i| Some(i + step))
            .take_while(|i| (0..=last).contains(i))
            .find(selectable);
        let behind = || {
            std::iter::successors(Some(at), |i| Some(i - step))
                .take_while(|i| (0..=last).contains(i))
                .find(selectable)
        };
        if let Some(i) = ahead.or_else(behind) {
            self.select(i as usize);
        }
    }

    pub fn toggle(&mut self, index: usize) -> bool {
        let Some(row) = self.rows.get(index).copied() else {
            return false;
        };
        let saved = match row {
            Row::Hint | Row::Note => return false,
            Row::Header { section, .. } => match section {
                Section::All => {
                    self.all_collapsed = !self.all_collapsed;
                    false
                }
                Section::Group(id) => {
                    let Some(i) = self.position(id) else {
                        return false;
                    };
                    let def = &mut self.groups[i].def;
                    def.collapsed = !def.collapsed;
                    true
                }
            },
            Row::Process { section, row, .. } => {
                let id = self.tree.nodes[row.node].id;
                let set = match section {
                    Section::All => &mut self.collapsed,
                    Section::Group(g) => self.group_collapsed.entry(g).or_default(),
                };
                match row.disclosure {
                    Disclosure::Leaf => return false,
                    Disclosure::Expanded => set.insert(id),
                    Disclosure::Collapsed => set.remove(&id),
                };
                false
            }
        };
        self.refresh_rows();
        saved
    }

    pub fn right(&mut self) -> bool {
        let i = self.selected_index;
        let Some(row) = self.rows.get(i).copied() else {
            return false;
        };
        let disclosure = match row {
            Row::Hint | Row::Note => return false,
            Row::Header { disclosure, .. } => disclosure,
            Row::Process { row, .. } => row.disclosure,
        };
        match disclosure {
            Disclosure::Collapsed => return self.toggle(i),
            Disclosure::Expanded => {
                let child = match (row, self.rows.get(i + 1)) {
                    (Row::Header { .. }, Some(Row::Process { .. })) => true,
                    (
                        Row::Process { section, row, .. },
                        Some(Row::Process {
                            section: s,
                            row: next,
                            ..
                        }),
                    ) => *s == section && next.depth == row.depth + 1,
                    _ => false,
                };
                if child {
                    self.select(i + 1);
                }
            }
            Disclosure::Leaf => {}
        }
        false
    }

    pub fn left(&mut self) -> bool {
        let i = self.selected_index;
        let Some(row) = self.rows.get(i).copied() else {
            return false;
        };
        match row {
            Row::Hint | Row::Note => false,
            Row::Header { disclosure, .. } => disclosure == Disclosure::Expanded && self.toggle(i),
            Row::Process { section, row, .. } => {
                if row.disclosure == Disclosure::Expanded {
                    return self.toggle(i);
                }
                let up = match self.section_parent(section, row.node) {
                    Some(p) => RowKey::Process(section, self.tree.nodes[p].id),
                    None => RowKey::Header(section),
                };
                if let Some(n) = self.index_of(up) {
                    self.select(n);
                }
                false
            }
        }
    }
}
