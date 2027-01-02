mod folding;
mod going;
mod lanes;
mod leading;
mod main_thread;
mod moving;
mod sorting;
mod standing;
mod tasks;

use std::path::PathBuf;

use serde_json::json;

use super::support::ended;
use super::{LONGEST_WAIT, MAIN, Room};
use crate::link::around::board::{AtBoard, BoardAct, BoardCard, BoardColumn, BoardLabel};
use crate::link::intent::Intent;
use crate::server::event::Event;
use crate::server::harness_call::{HarnessCall, ShownPage};
use crate::store::pages::PageFile;
use crate::thread::ThreadId;
use crate::thread::transcript::Content;

type Place = (BoardColumn, Option<BoardLabel>);

const READY: Place = (BoardColumn::Ready, None);
const PARKED: Place = (BoardColumn::Parked, None);
const WORKING: Place = (BoardColumn::Working, None);
const DONE: Place = (BoardColumn::Done, None);

fn needs_you(label: BoardLabel) -> Place {
    (BoardColumn::NeedsYou, Some(label))
}

fn said_anew(text: &str) -> serde_json::Value {
    json!({ "event": "text", "data": { "messageId": null, "text": text } })
}

impl Room {
    fn offers_agents(&mut self, agents: &[(&str, bool)]) {
        self.offers_forking(agents, true);
    }

    fn offers_forking(&mut self, agents: &[(&str, bool)], can_fork: bool) {
        let agents = agents.iter().map(|(id, has_tools)| {
            json!({
                "id": id, "name": id, "colour": "#4f39f6",
                "installCommand": "", "signInCommand": "",
                "minVersion": "1.0.0", "steering": true, "images": true,
                "harnessTools": has_tools, "forking": can_fork, "modes": [],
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

    fn turn_says(&mut self, thread: u64, text: &str) {
        self.goes_to(thread);
        self.starts_turn("go");
        self.hears(thread, said_anew(text));
        self.hears(thread, ended());
    }

    fn hears_until(&mut self, is_so: impl Fn(&mut Self) -> bool) {
        self.pump();
        while !is_so(self) {
            let note = self.notes.recv_timeout(LONGEST_WAIT);
            self.note(note.expect("another note"));
        }
    }

    fn page_comes(&mut self, thread: u64, html: &str) {
        let page = ShownPage {
            title: "Summary".to_string(),
            html: Some(html.to_string()),
            path: None,
            pin: false,
        };
        let call = HarnessCall::ShowPage(page);
        self.desk.called(ThreadId(thread), 1, call);
        self.hears_until(|room| room.page_file(thread).is_some());
    }

    fn page_file(&self, thread: u64) -> Option<PathBuf> {
        let mut entries = self.talk_of(thread).thread.transcript().entries().iter();
        let page = entries.find(|entry| matches!(entry.content, Content::Page(_)))?;
        let file = PageFile {
            thread: ThreadId(thread),
            entry: page.key,
        };
        Some(file.path(self.desk.store.folder()))
    }
}
