use serde_json::{Value, json};

use super::{text, turn};
use crate::desk::Note;
use crate::desk::tests::LONGEST_WAIT;
use crate::desk::tests::fixture::failed;
use crate::desk::tests::hand::{App, launch};
use crate::desk::tests::support::ended;
use crate::link::intent::{Decision, Intent};
use crate::server::command::Command;
use crate::server::event::Event;
use crate::thread::ThreadId;

const MORE_THAN_AT_ONCE: usize = 1_200_000;
const LOOKUP: u64 = 5;

fn event(thread: u64, update: Value) -> Event {
    let update = serde_json::from_value(update).expect("an update in the server's shape");
    let thread = ThreadId(thread);
    Event::Update { thread, update }
}

fn looks_up(what: &Value) -> Value {
    json!({ "event": "lookUp", "data": { "lookup": LOOKUP, "what": what } })
}

fn search(words: &str) -> Value {
    looks_up(&json!({ "kind": "search", "words": words }))
}

fn big(id: usize) -> Value {
    json!({ "event": "tool", "data": {
        "id": format!("big-{id}"),
        "title": "Read a.rs",
        "kind": "read",
        "status": "completed",
        "paths": ["a.rs"],
        "content": [{ "kind": "text", "value": "x".repeat(MORE_THAN_AT_ONCE) }],
    }})
}

fn searching(parts: usize) -> App {
    let mut app = launch(2, &[1], |_| {});
    app.works(2);
    app.does(Intent::Open { thread: 1 });
    app.starts_turn("walrus");
    app.update(1, text("Looking."));
    for id in 0..parts {
        app.update(1, big(id));
    }
    app.room.desk.route(event(1, search("walrus")));
    assert!(answers(&app).is_empty(), "the search is over");
    app
}

fn answers(app: &App) -> Vec<String> {
    let told = app.room.to_agents().into_iter();
    let found = told.filter_map(|command| match command {
        Command::Found { text, .. } => Some(text),
        _ => None,
    });
    found.collect()
}

fn one_step(app: &mut App) -> bool {
    let note = app.room.notes.recv_timeout(LONGEST_WAIT).expect("a note");
    let is_step = matches!(note, Note::SearchOn { .. });
    app.room.desk.take(note);
    is_step
}

#[test]
fn a_look_up_is_answered_from_its_own_thread_only() {
    let mut app = launch(2, &[1], |_| {});
    app.does(Intent::Open { thread: 2 });
    app.starts_turn("walrus of the other thread");
    app.update(2, ended());
    app.does(Intent::Open { thread: 1 });
    turn(&mut app, "walrus of this thread", "noted");
    app.starts_turn("look it up");

    app.update(1, search("walrus"));

    let found = app.told("found", "text");
    let [Value::String(found)] = &found[..] else {
        panic!("{found:?}");
    };
    assert!(found.contains("walrus of this thread"), "{found}");
    assert!(!found.contains("other thread"), "{found}");
    assert_eq!(app.told("found", "lookup"), [json!(LOOKUP)]);
}

#[test]
fn an_entry_is_read_by_its_position() {
    let mut app = launch(1, &[1], |_| {});
    turn(&mut app, "the word is walrus", "noted");
    app.starts_turn("look it up");

    let first = json!({ "kind": "read", "position": 1, "count": 1, "from": 0 });
    app.update(1, looks_up(&first));

    let found = app.told("found", "text");
    let found = found[0].as_str().expect("an answer");
    assert!(found.contains("the word is walrus"), "{found}");
    assert!(!found.contains("noted"), "{found}");
}

#[test]
fn removing_the_thread_while_the_agent_waits_ends_the_turn() {
    let mut app = searching(1);

    app.room.intend(Intent::Remove { thread: 1 });
    app.room.decides(Decision::Confirm);
    app.settle();

    assert_eq!(app.told("close", "thread"), [json!(1)]);
    assert!(app.told("found", "text").is_empty());
    assert!(app.room.record(1).is_none());
    assert!(app.room.record(2).is_some());
}

#[test]
fn another_thread_is_heard_between_two_steps_of_a_search() {
    let mut app = searching(3);
    let run = app.room.desk.run;
    let title = json!({ "event": "title", "data": { "title": "Heard meanwhile" } });
    let heard = event(2, title);
    let sent = app.room.desk.inbox.send(Note::Server { run, event: heard });
    sent.expect("a desk that listens");
    let titled = |app: &App| app.room.record(2).expect("a thread").title.clone();

    let mut steps = 0;
    while titled(&app).as_deref() != Some("Heard meanwhile") {
        steps += usize::from(one_step(&mut app));
        app.room.desk.hear_touched();
        assert!(steps <= 1, "the search went first");
    }
    assert!(answers(&app).is_empty(), "the search was over before");
    app.settle();
    let found = app.told("found", "text");
    assert_eq!(found.len(), 1);
}

#[test]
fn a_search_ends_with_the_session_that_asked() {
    let mut app = searching(1);

    app.room
        .desk
        .route(event(1, failed("The agent ended.", true)));
    app.settle();

    assert!(app.told("found", "text").is_empty());
}
