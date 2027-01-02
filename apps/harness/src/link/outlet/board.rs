use std::sync::Arc;

use super::only::Only;
use crate::link::around::board::{Apparatus, BoardCard, BoardGoing, BoardLanes, Leading};
use crate::link::change::Change;

#[derive(Default)]
pub struct Board {
    pub apparatus: Apparatus,
    pub cards: Arc<Vec<BoardCard>>,
    pub lanes: Arc<BoardLanes>,
    pub here: Option<BoardCard>,
    pub going: BoardGoing,
    pub leading: Option<Leading>,
}

#[derive(Default)]
pub struct Sent {
    apparatus: Only<Apparatus>,
    cards: Only<Arc<Vec<BoardCard>>>,
    lanes: Only<Arc<BoardLanes>>,
    here: Only<Option<BoardCard>>,
    going: Only<BoardGoing>,
    leading: Only<Option<Leading>>,
}

impl Sent {
    pub fn changes(&mut self, now: &Board) -> Vec<Change> {
        let apparatus = self.apparatus.changed(&now.apparatus);
        let cards = self.cards.changed(&now.cards);
        let lanes = self.lanes.changed(&now.lanes);
        let here = self.here.changed(&now.here);
        let going = self.going.changed(&now.going);
        let leading = self.leading.changed(&now.leading);
        let changes = [
            apparatus.map(|apparatus| Change::Apparatus { apparatus }),
            cards.map(|cards| Change::Board {
                cards: cards.to_vec(),
            }),
            lanes.map(|lanes| Change::BoardLanes {
                lanes: BoardLanes::clone(&lanes),
            }),
            here.map(|card| Change::BoardHere { card }),
            going.map(|going| Change::BoardGoing { going }),
            leading.map(|leading| Change::Leading { leading }),
        ];
        changes.into_iter().flatten().collect()
    }
}
