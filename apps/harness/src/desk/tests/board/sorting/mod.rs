mod ending;
mod reading;

use serde_json::{Value, json};

use super::{BoardLabel, PARKED, READY, Room, WORKING, needs_you};
use crate::desk::tests::LONGEST_WAIT;
use crate::desk::timers::Purpose;
use crate::server::command::Command;
use crate::server::event::Event;
use crate::server::small::{SmallFailure, SmallPurpose};
use crate::thread::ThreadId;

pub struct Asked {
    pub thread: u64,
    request: u64,
    text: String,
}

impl Asked {
    fn entries(&self) -> usize {
        let lines = self.text.lines();
        lines
            .filter(|line| line.starts_with('[') && line.ends_with(':'))
            .count()
    }
}

fn answer(says_next: bool, place: &str, line: &str) -> Value {
    json!({
        "saysNext": says_next, "place": place, "line": line,
        "progress": "", "isRisky": false,
    })
}

impl Room {
    pub fn offers_small(&mut self) {
        let agents = json!([{
            "id": "fake", "name": "fake", "colour": "#4f39f6",
            "installCommand": "", "signInCommand": "", "minVersion": "1.0.0",
            "steering": true, "images": true, "harnessTools": true, "modes": [],
            "smallRoom": 100_000,
            "state": { "kind": "ready", "path": "/fake", "version": "1.0.0" },
        }]);
        let agents = serde_json::from_value(agents).expect("an agent with a small model");
        self.desk.route(Event::Harnesses(agents));
        self.pump();
    }

    fn with_small(threads: u64) -> Self {
        let mut room = Self::with_board(threads, None);
        for thread in 1..=threads {
            room.desk
                .write_down(ThreadId(thread), |record| record.has_talked = false);
        }
        room.offers_small();
        room
    }

    fn asked_now(&self) -> Vec<Asked> {
        let commands = self.to_agents().into_iter();
        let asked = commands.filter_map(|command| match command {
            Command::AskSmall {
                thread,
                purpose: SmallPurpose::Sorting,
                request,
                text,
                ..
            } => Some(Asked {
                thread: thread.0,
                request,
                text,
            }),
            _ => None,
        });
        asked.collect()
    }

    fn asks_small_for(&mut self, threads: usize) -> Vec<Asked> {
        self.pump();
        let mut asked = self.asked_now();
        while asked.len() < threads {
            let note = self.notes.recv_timeout(LONGEST_WAIT);
            self.note(note.expect("a conversation to sort"));
            asked.extend(self.asked_now());
        }
        assert_eq!(asked.len(), threads);
        asked
    }

    pub fn asks_small(&mut self) -> Asked {
        self.asks_small_for(1).remove(0)
    }

    fn hears_small(&mut self, asked: &Asked, outcome: Result<Value, SmallFailure>) {
        self.desk.route(Event::Sorted {
            thread: ThreadId(asked.thread),
            request: asked.request,
            outcome,
        });
        self.pump();
    }

    pub fn sorts(&mut self, asked: &Asked, place: &str, line: &str) {
        self.hears_small(asked, Ok(answer(true, place, line)));
    }

    fn asks_no_more(&self) -> bool {
        let mut threads = self.desk.store.saved().threads.iter();
        let is_idle = threads.all(|record| !self.desk.timers.has(Purpose::Sorting(record.id)));
        is_idle && self.asked_now().is_empty()
    }
}

fn being_sorted() -> (Room, Asked) {
    let mut room = Room::with_small(1);
    room.turn_says(1, "The next step is the list.");
    let asked = room.asks_small();
    (room, asked)
}

#[test]
fn a_reply_is_in_working_until_the_model_has_placed_it() {
    // TEST_POINT: R32 and the Model, each place with its line
    let places = [
        ("ready", READY),
        ("decide", needs_you(BoardLabel::Decide)),
        ("check", needs_you(BoardLabel::Check)),
        ("parked", PARKED),
    ];
    for (place, wanted) in places {
        let (mut room, asked) = being_sorted();
        assert_eq!(room.card_place(1), WORKING);
        assert!(room.card(1).can_settle, "being sorted is no work (R17)");
        room.sorts(&asked, place, "  One\nline ");
        assert_eq!(room.card_place(1), wanted);
        assert_eq!(room.card(1).line, "One line");
        assert!(room.asks_no_more());
    }
}

#[test]
fn what_was_sorted_is_not_sorted_again_after_a_restart() {
    // TEST_POINT: R9, also when the model could not place it
    for says_next in [true, false] {
        let (mut room, mut asked) = being_sorted();
        while !says_next && asked.entries() == 1 {
            room.hears_small(&asked, Ok(answer(false, "check", "")));
            asked = room.asks_small();
        }
        room.hears_small(&asked, Ok(answer(says_next, "ready", "The list")));
        let mut room = room.restart();
        room.offers_small();
        room.cards();
        assert!(room.asks_no_more());
    }
}
