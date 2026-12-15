use std::time::Instant;

use gpui::{Context, KeyDownEvent, Window};

use crate::model::Row;
use crate::shell::Shell;

impl Shell {
    pub fn on_type_ahead(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let m = &e.keystroke.modifiers;
        let blocked = self.menu.is_some()
            || self.dialog.is_some()
            || self.confirm.is_some()
            || self.ending.is_some();
        if m.control || m.alt || m.platform || m.function || blocked || !self.keys_live(window) {
            return;
        }
        let typed = e.keystroke.key_char.as_deref().unwrap_or(&e.keystroke.key);
        let mut chars = typed.chars();
        let (Some(ch), None) = (chars.next(), chars.next()) else {
            return;
        };
        if !ch.is_alphanumeric() {
            return;
        }
        let current = self.model.selected_index();
        let section = current.and_then(|i| match self.model.rows.get(i) {
            Some(Row::Header { section, .. } | Row::Process { section, .. }) => Some(*section),
            _ => None,
        });
        let nodes = &self.model.tree.nodes;
        let names: Vec<Option<&str>> = self
            .model
            .rows
            .iter()
            .map(|row| match row {
                Row::Process {
                    section: s, row, ..
                } if section.is_none_or(|f| f == *s) => Some(nodes[row.node].name.as_ref()),
                _ => None,
            })
            .collect();
        if let Some(i) = self.type_ahead.find(ch, Instant::now(), &names, current) {
            cx.stop_propagation();
            self.model.select(i);
            self.reveal_selection();
            cx.notify();
        }
    }
}
