use std::sync::Arc;

use super::only::Only;
use crate::link::around::board::{Apparatus, BoardCard};
use crate::link::change::Change;

#[derive(Default)]
pub struct Board {
    pub apparatus: Apparatus,
    pub cards: Arc<Vec<BoardCard>>,
}

#[derive(Default)]
pub struct Sent {
    apparatus: Only<Apparatus>,
    cards: Only<Arc<Vec<BoardCard>>>,
}

impl Sent {
    pub fn changes(&mut self, now: &Board) -> Vec<Change> {
        let apparatus = self.apparatus.changed(&now.apparatus);
        let cards = self.cards.changed(&now.cards);
        let changes = [
            apparatus.map(|apparatus| Change::Apparatus { apparatus }),
            cards.map(|cards| Change::Board {
                cards: cards.to_vec(),
            }),
        ];
        changes.into_iter().flatten().collect()
    }
}
