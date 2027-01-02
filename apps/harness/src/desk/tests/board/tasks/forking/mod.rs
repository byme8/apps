mod asking;
mod boxes;
mod copies;
mod failing;

use serde_json::json;

use super::{Led, led};
use crate::desk::tests::MAIN;
use crate::desk::tests::board::BoardAct;
use crate::link::compose::message_box::BoxAct;
use crate::link::compose::new_task::NewTask;
use crate::link::intent::Intent;
use crate::thread::ThreadId;

const BOX: u64 = 1 << 52;
const DIRECTION: &str = "Try it without a new format";

impl Led {
    fn threads(&self) -> Vec<u64> {
        let threads = self.app.room.desk.store.saved().threads.iter();
        threads.map(|record| record.id.0).collect()
    }

    fn shown_box(&self) -> Option<NewTask> {
        let desk = &self.app.room.desk;
        desk.composing_of(desk.window(MAIN)?).new_task
    }

    fn opens_fork(&mut self, thread: u64) -> NewTask {
        self.acts(BoardAct::Fork { thread });
        self.shown_box().expect("the box of the fork")
    }

    fn closes_box(&mut self) {
        self.acts(BoardAct::NewTask { is_shown: false });
    }

    fn types_in_box(&mut self, text: &str) {
        let of_box = self.shown_box().expect("a box").thread;
        let typed = self.app.room.typed_in(of_box, text);
        self.app.does(Intent::Typed(typed));
    }

    fn sends_box(&mut self, text: &str) {
        let of_box = self.shown_box().expect("a box").thread;
        let typed = self.app.room.typed_in(of_box, text);
        self.app.does(Intent::Send(typed));
        self.closes_box();
    }

    fn forks(&mut self, thread: u64, text: &str) -> u64 {
        let before = self.threads();
        self.opens_fork(thread);
        self.sends_box(text);
        let now = self.threads();
        let mut new = now.into_iter().filter(|thread| !before.contains(thread));
        new.next().expect("the copy")
    }

    fn has_box_of(&self, thread: u64) -> bool {
        let talks = &self.app.room.desk.talks;
        talks.contains_key(&ThreadId(BOX | thread))
    }

    fn hands_over(&mut self, thread: u64, agent: &str) {
        let agent = agent.to_string();
        let act = BoxAct::PickAgent { agent, model: None };
        self.app.does(Intent::Open { thread });
        self.app.does(Intent::Compose { thread, act });
    }

    fn goes_to_board(&mut self) {
        self.acts(BoardAct::ShowBoard);
        self.app.room.cards();
    }
}

fn exporter() -> (Led, u64) {
    let mut led = led(1, |_| {});
    let exporter = led.finished("Exporter");
    led.goes_to_board();
    (led, exporter)
}

fn working(led: &mut Led, title: &str) -> u64 {
    led.gives_new(json!({ "title": title }))
}
