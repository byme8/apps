use gpui::Context;

use super::Pane;
use super::conversation::{Conversation, Row};
use super::sub_agent::source::Source;
use crate::thread::transcript::Entry;

impl Conversation {
    pub fn sync(&mut self, source: &Source, cx: &mut Context<Pane>) {
        let entries = source.entries;
        let was_last = self.rows.last().map(|row| row.key);
        self.drop_removed(entries);
        for (at, (row, entry)) in self.rows.iter_mut().zip(entries).enumerate() {
            if row.revision != entry.revision {
                row.revision = entry.revision;
                if let Some(shown) = &mut row.shown {
                    shown.refresh(entry, source.told(entry.key), cx);
                }
                self.list.remeasure_items(at..at + 1);
            }
        }
        let known = self.rows.len();
        if known < entries.len() {
            self.rows.extend(entries[known..].iter().map(Row::new));
            self.list.splice(known..known, entries.len() - known);
        }
        if was_last != self.rows.last().map(|row| row.key) {
            let ends = [known.checked_sub(1), self.rows.len().checked_sub(1)];
            for at in ends.into_iter().flatten() {
                self.list.remeasure_items(at..at + 1);
            }
        }
        self.show_working(source.preparing().is_some());
        self.fold(source, cx);
        self.mark_answers(source);
    }

    fn drop_removed(&mut self, entries: &[Entry]) {
        let mut at = 0;
        while let Some(row) = self.rows.get(at) {
            let wanted = entries.get(at).map(|entry| entry.key);
            if wanted == Some(row.key) {
                at += 1;
                continue;
            }
            let kept = self.rows[at..]
                .iter()
                .position(|row| Some(row.key) == wanted);
            let end = kept.map_or(self.rows.len(), |after| at + after);
            self.rows.drain(at..end);
            self.list.splice(at..end, 0);
            if at < self.rows.len() {
                self.list.remeasure_items(at..at + 1);
            }
        }
    }
}
