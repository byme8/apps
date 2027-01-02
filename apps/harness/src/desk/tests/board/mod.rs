mod main_thread;
mod standing;

use serde_json::json;

use super::{MAIN, Room};
use crate::link::around::board::{AtBoard, BoardAct, BoardCard, BoardColumn, BoardLabel};
use crate::link::intent::Intent;
use crate::server::event::Event;

type Place = (BoardColumn, Option<BoardLabel>);

const WORKING: Place = (BoardColumn::Working, None);
const DONE: Place = (BoardColumn::Done, None);

fn needs_you(label: BoardLabel) -> Place {
    (BoardColumn::NeedsYou, Some(label))
}

impl Room {
    fn offers_agents(&mut self, agents: &[(&str, bool)]) {
        let agents = agents.iter().map(|(id, has_tools)| {
            json!({
                "id": id, "name": id, "colour": "#4f39f6",
                "installCommand": "", "signInCommand": "",
                "minVersion": "1.0.0", "steering": true, "images": true,
                "harnessTools": has_tools, "modes": [],
                "state": { "kind": "ready", "path": "/fake", "version": "1.0.0" },
            })
        });
        let agents = serde_json::from_value(agents.collect()).expect("agents");
        self.desk.route(Event::Harnesses(agents));
        self.pump();
    }

    fn at_board(&mut self, act: BoardAct) {
        self.does(Intent::Board(AtBoard { act }));
    }

    fn with_board(threads: u64, open: Option<u64>) -> Self {
        let mut room = Self::with(threads, open);
        room.offers_agents(&[("fake", true)]);
        room.at_board(BoardAct::Switch { is_on: true });
        room
    }

    fn cards(&mut self) -> Vec<BoardCard> {
        self.desk.hear_touched();
        self.desk.refresh_list();
        self.desk.listing.board.to_vec()
    }

    fn card(&mut self, thread: u64) -> BoardCard {
        let mut cards = self.cards().into_iter();
        cards.find(|card| card.thread == thread).expect("a card")
    }

    fn card_place(&mut self, thread: u64) -> Place {
        let card = self.card(thread);
        (card.column, card.label)
    }

    fn main_thread(&self) -> u64 {
        let main = self.desk.store.saved().apparatus.main;
        main.expect("a main thread").0
    }

    fn looks_away(&mut self) {
        self.desk.window_mut(MAIN).expect("a window").is_active = false;
    }
}
