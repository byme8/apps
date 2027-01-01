mod asking;
mod card;
mod citing;
mod coming_back;
mod compacting;
mod forking;
mod limits;
mod looking;
mod offers;
mod recovering;
mod repository;
mod sub_agent;
mod switching;
mod topics;

use std::thread::sleep;
use std::time::Duration;

use flume::Receiver;
use serde_json::{Value, json};

use super::fixture::{self, FIRST};
use super::hand::{App, launch};
use super::support::ended;
use super::{LONGEST_WAIT, MAIN, Room};
use crate::desk::timers::Purpose;
use crate::link::around::details::Details;
use crate::link::change::{Batch, Change};
use crate::link::compose::message_box::BoxAct;
use crate::link::compose::options::{LevelGroup, Options};
use crate::link::intent::Intent;
use crate::link::outlet::around::Around;
use crate::link::scope::Scope;
use crate::server::event::{ConfigOption, Event};
use crate::thread::opening::offer::Offer;

const BETWEEN_LOOKS: Duration = Duration::from_millis(10);
const SECOND: &str = "second";
const SMALL_ROOM: usize = 240_000;

fn text(text: &str) -> Value {
    json!({ "event": "text", "data": { "messageId": null, "text": text } })
}

fn offered() -> Vec<ConfigOption> {
    let values = |names: &[&str]| {
        let values = names
            .iter()
            .map(|name| json!({ "value": name.to_lowercase(), "name": name }));
        values.collect::<Vec<_>>()
    };
    let options = serde_json::from_value(json!([
        { "id": "model", "name": "Model", "groups": [{ "values": values(&["Wide", "Narrow"]) }] },
        { "id": "effort", "name": "Effort", "groups": [{ "values": values(&["Light", "Deep"]) }] },
    ]));
    options.expect("options in the server's shape")
}

fn say_two_agents(app: &mut App) {
    let mut second = fixture::harness(SECOND, "Second agent");
    second.small_room = Some(SMALL_ROOM);
    let both = vec![fixture::harness(FIRST, "Fake agent"), second];
    app.say(Event::Harnesses(both));
}

fn two_agents() -> App {
    let mut app = launch(1, &[1], |_| {});
    let conversations = app.room.desk.store.conversations();
    let offer = Offer {
        options: offered(),
        commands: Vec::new(),
    };
    let folder = &app.room.record(1).expect("a thread").folder;
    conversations.keep_offer(SECOND, folder, offer);
    app.hand.offers.insert(SECOND.to_string(), offered());
    say_two_agents(&mut app);
    until(&mut app, |options| {
        options.others.iter().any(|other| !other.models.is_empty())
    });
    app
}

fn options(app: &App) -> Options {
    app.room.talk_of(1).options().expect("options")
}

fn until(app: &mut App, is_so: impl Fn(&Options) -> bool) {
    while !is_so(&options(app)) {
        let note = app.room.notes.recv_timeout(LONGEST_WAIT);
        app.room.desk.take(note.expect("what was waited for"));
        app.settle();
    }
}

fn names(groups: &[LevelGroup]) -> Vec<&str> {
    let levels = groups.iter().flat_map(|group| &group.levels);
    levels.map(|level| level.name.as_str()).collect()
}

fn pick(app: &mut App, agent: &str, model: Option<&str>) {
    let agent = agent.to_string();
    let model = model.map(str::to_string);
    let act = BoxAct::PickAgent { agent, model };
    app.does(Intent::Compose { thread: 1, act });
}

fn turn(app: &mut App, message: &str, reply: &str) {
    app.starts_turn(message);
    app.update(1, text(reply));
    let mark = json!({ "event": "mark", "data": { "mark": reply } });
    app.update(1, mark);
    app.update(1, ended());
}

pub fn agent(id: &str, state: &str) -> Value {
    let ended = (state != "working").then_some(43_000);
    json!({ "event": "subAgents", "data": { "list": [{
        "id": id, "name": "Find it", "state": state, "started": 1_000, "ended": ended,
        "context": 16_902
    }] } })
}

pub fn step(id: &str, event: &str, data: Value) -> Value {
    let step = json!({ "event": event, "data": data });
    json!({ "event": "subAgentStep", "data": { "id": id, "step": step } })
}

pub fn edit(id: &str, new: &str) -> Value {
    let diff = json!({ "path": "/work/src/list.rs", "old": "one\ntwo\n", "new": new });
    json!({
        "id": id, "title": "Edit", "kind": "edit", "status": "completed",
        "content": [{ "kind": "diff", "value": diff }],
    })
}

pub fn changes(batches: &Receiver<Batch>) -> Vec<Change> {
    let batches = batches.try_iter();
    batches.flat_map(|batch| batch.changes).collect()
}

impl Room {
    fn around(&mut self) -> Around {
        self.desk.show();
        self.desk
            .around_of(self.desk.window(MAIN).expect("the window"))
    }

    fn details(&mut self) -> Details {
        self.desk.show();
        while self.desk.timers.has(Purpose::Details) {
            sleep(BETWEEN_LOOKS);
            self.desk.show();
        }
        self.around().details.expect("the card of a thread")
    }

    fn shows_run(&mut self, run: Option<&str>) {
        let scope = Scope {
            thread: self.thread(),
            sub_agent: run.map(str::to_string),
        };
        self.does(Intent::Show { scope });
    }

    fn scope(&self) -> Scope {
        let window = self.desk.window(MAIN).expect("the window");
        window.open.clone().expect("a thread")
    }
}
