use super::cards::Column;
use crate::desk::{Desk, WindowName};
use crate::link::around::board::BoardColumn;
use crate::thread::ThreadId;

impl Desk {
    pub(in crate::desk) fn after(&self, name: WindowName, left: &[ThreadId]) -> Option<Next> {
        let open = self.open_in(name).filter(|open| left.contains(open))?;
        if !self.store.saved().apparatus.is_on {
            return None;
        }
        let board = self.listing.board.iter();
        let waiting = board.filter(|card| card.column == BoardColumn::NeedsYou);
        let mut waiting: Vec<ThreadId> = waiting.map(|card| ThreadId(card.thread)).collect();
        if let Some(at) = waiting.iter().position(|thread| *thread == open) {
            waiting.rotate_left(at);
        }
        Some(Next(waiting))
    }

    pub(in crate::desk) fn go_to_next(&mut self, name: WindowName, next: Option<Next>) {
        let Some(Next(waiting)) = next else {
            return;
        };
        let needs_you = |thread: &ThreadId| {
            let record = self.store.thread(*thread).filter(|r| r.is_listed());
            let card = record.and_then(|record| self.card(record));
            card.is_some_and(|card| card.column == Column::NeedsYou)
        };
        match waiting.into_iter().find(needs_you) {
            Some(thread) => self.open(name, thread),
            None => self.close_window_thread(name),
        }
    }
}

pub struct Next(Vec<ThreadId>);
