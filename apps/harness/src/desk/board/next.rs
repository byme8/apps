use crate::desk::{Desk, WindowName};
use crate::link::around::board::{BoardCard, BoardColumn};
use crate::thread::ThreadId;

pub struct Next {
    turn: Vec<ThreadId>,
    left: Vec<ThreadId>,
    board: Option<String>,
}

fn turn_from(mut board: Vec<ThreadId>, open: ThreadId) -> Vec<ThreadId> {
    if let Some(at) = board.iter().position(|thread| *thread == open) {
        board.rotate_left(at);
    }
    board
}

fn threads<'a>(cards: impl Iterator<Item = &'a BoardCard>) -> Vec<ThreadId> {
    cards.map(|card| ThreadId(card.thread)).collect()
}

impl Desk {
    fn needing(&self, board: Option<&String>) -> (Vec<ThreadId>, Vec<ThreadId>) {
        let cards = self.listing.board.iter();
        let needing = cards.filter(|card| card.column == BoardColumn::NeedsYou);
        let (own, others): (Vec<_>, Vec<_>) =
            needing.partition(|card| card.board.as_ref() == board);
        (threads(own.into_iter()), threads(others.into_iter()))
    }

    pub(in crate::desk) fn after(&self, name: WindowName, left: &[ThreadId]) -> Option<Next> {
        let open = self.open_in(name).filter(|open| left.contains(open))?;
        if !self.store.saved().apparatus.is_on {
            return None;
        }
        let board = self.card_shown(open).and_then(|card| card.board);
        let (own, others) = self.needing(board.as_ref());
        Some(Next {
            turn: [turn_from(own, open), others].concat(),
            left: left.to_vec(),
            board,
        })
    }

    pub(in crate::desk) fn go_to_next(&mut self, name: WindowName, next: Option<Next>) {
        let Some(Next { turn, left, board }) = next else {
            return;
        };
        self.refresh_list();
        let (own, others) = self.needing(board.as_ref());
        let mut needing = [own, others].concat();
        needing.retain(|thread| !left.contains(thread));
        let in_turn = turn.iter().find(|thread| needing.contains(thread));
        match in_turn.or_else(|| needing.first()).copied() {
            Some(thread) => self.open(name, thread),
            None => self.close_window_thread(name),
        }
    }
}
