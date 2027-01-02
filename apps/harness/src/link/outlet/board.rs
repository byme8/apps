use std::sync::Arc;

use super::only::Only;
use crate::link::around::board::{Apparatus, BoardCard, BoardGoing};
use crate::link::change::Change;

#[derive(Default)]
pub struct Board {
    pub apparatus: Apparatus,
    pub cards: Arc<Vec<BoardCard>>,
    pub here: Option<BoardCard>,
    pub going: BoardGoing,
}

#[derive(Default)]
pub struct Sent {
    apparatus: Only<Apparatus>,
    cards: Only<Arc<Vec<BoardCard>>>,
    here: Only<Option<BoardCard>>,
    going: Only<BoardGoing>,
}

impl Sent {
    pub fn changes(&mut self, now: &Board) -> Vec<Change> {
        let apparatus = self.apparatus.changed(&now.apparatus);
        let cards = self.cards.changed(&now.cards);
        let here = self.here.changed(&now.here);
        let going = self.going.changed(&now.going);
        let changes = [
            apparatus.map(|apparatus| Change::Apparatus { apparatus }),
            cards.map(|cards| Change::Board {
                cards: cards.to_vec(),
            }),
            here.map(|card| Change::BoardHere { card }),
            going.map(|going| Change::BoardGoing { going }),
        ];
        changes.into_iter().flatten().collect()
    }
}
