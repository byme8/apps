use super::cards::{Card, Label};
use crate::desk::Desk;
use crate::desk::talk::Talk;
use crate::desk::talk::written::Written;
use crate::link::around::board::{BoardColumn, BoardLabel, Leading};
use crate::thread::ending::BY_USER;

fn needs_user(card: &Card) -> bool {
    match card.label {
        Some(Label::Permission | Label::Question | Label::Message | Label::Failed) => true,
        Some(Label::Stopped) => card.line != BY_USER,
        _ => false,
    }
}

impl Desk {
    pub(super) fn leading(&self) -> Option<Leading> {
        let apparatus = self.store.saved().apparatus;
        let main = apparatus.main.filter(|_| apparatus.is_on)?;
        let record = self.store.thread(main)?;
        let talk = self.talks.get(&main);
        let card = self.card(record);
        let written = talk.map_or_else(
            || Written::kept(record, apparatus.is_returned),
            Talk::written,
        );
        let waiting = talk.map_or(record.unsent.queue.len(), |talk| {
            talk.thread.queue().messages().count()
        });
        let needs_user = written.is_back || card.as_ref().is_some_and(needs_user);
        Some(Leading {
            column: card.as_ref().map(|card| BoardColumn::from(card.column)),
            label: card
                .as_ref()
                .and_then(|card| card.label)
                .map(BoardLabel::from),
            line: card.map_or_else(String::new, |card| card.line),
            written: written.line,
            needs_user,
            is_back: written.is_back,
            waiting,
        })
    }
}
