use serde_json::{Value, json};

use crate::desk::Note;
use crate::desk::tests::fixture::{FIRST, harness};
use crate::desk::tests::hand::{App, launch};
use crate::desk::tests::support::{ended, said};
use crate::desk::tests::{LONGEST_WAIT, MAIN};
use crate::link::intent::Intent;
use crate::link::threads::Mark;
use crate::server::connection::Connection;
use crate::server::event::Event;
use crate::store::tree::Place;
use crate::thread::ThreadId;

pub fn slow_start(more: &Value) -> Value {
    let mut start = json!({ "kind": "createThread", "prompt": "Count", "model": "small" });
    for (name, value) in more.as_object().into_iter().flatten() {
        start[name] = value.clone();
    }
    start
}

pub fn working() -> App {
    let mut app = launch(4, &[1], |saved| {
        saved.add_group("Release".to_string());
    });
    app.starts_turn("go");
    app
}

pub fn text(answer: &Value) -> &str {
    answer["text"].as_str().expect("a text")
}

pub fn answered(app: &mut App, call: u64) -> Value {
    while app.answer_to(call).is_none() {
        let note = app.room.notes.recv_timeout(LONGEST_WAIT);
        app.room.desk.take(note.expect("an answer in time"));
        app.settle();
    }
    app.answer_to(call).expect("an answer")
}

fn looked(app: &mut App) {
    loop {
        let note = app.room.notes.recv_timeout(LONGEST_WAIT);
        let note = note.expect("the end of the look");
        let is_wanted = matches!(note, Note::Looked { .. });
        app.room.desk.take(note);
        if is_wanted {
            app.settle();
            return;
        }
    }
}

fn threads(app: &App) -> usize {
    app.room.desk.store.saved().threads.len()
}

#[test]
fn a_started_thread_works_without_a_window_and_unfolds_nothing() {
    let mut app = working();
    app.room
        .desk
        .write_down(ThreadId(1), |record| record.folded = true);

    let told = app.call(&json!({ "kind": "createThread", "prompt": "Count the files" }));

    let started = told["about"]["thread"].as_u64().expect("a thread");
    assert_eq!(app.room.open(), Some(1));
    assert!(app.room.record(1).expect("a record").folded);
    assert_eq!(app.told("prompt", "thread"), [json!(1), json!(started)]);
    assert!(
        app.room
            .desk
            .window(MAIN)
            .is_some_and(|w| !w.visited.contains(&ThreadId(started)))
    );
}

#[test]
fn a_prompt_that_waited_when_harness_ended_is_held_until_the_user_sends_it() {
    let mut app = working();
    app.hand.holds_openings = true;
    let told = app.call(&json!({ "kind": "createThread", "prompt": "Count the files" }));
    let started = told["about"]["thread"].as_u64().expect("a thread");

    let mut app = app.restart();
    assert_eq!(app.mark(started), Mark::Held);
    app.does(Intent::Open { thread: started });
    assert_eq!(app.mark(started), Mark::Held);
    assert!(app.told("prompt", "thread").is_empty());
}

#[test]
fn a_second_message_waits_until_the_first_has_started_the_agent() {
    let mut app = working();
    app.hand.holds_openings = true;
    let send = |text: &str| json!({ "kind": "sendMessage", "thread": 2, "text": text });
    let first = app.call(&send("One"));
    assert_eq!(text(&first), "A turn starts there with it.");
    let second = app.call(&send("Two"));
    assert!(text(&second).starts_with("Other work comes first there."));

    app.open_held();
    assert_eq!(app.told("prompt", "thread"), [1, 2]);
    app.update(2, ended());
    assert_eq!(app.told("prompt", "thread"), [1, 2, 2]);
}

#[test]
fn an_agent_that_went_away_meanwhile_starts_nothing() {
    let mut app = working();
    let own = harness(FIRST, "Fake agent");
    let both = vec![own.clone(), harness("second", "Second agent")];
    app.say(Event::Harnesses(both));
    let call = app.calls(1, &slow_start(&json!({ "agent": "second" })));
    app.say(Event::Harnesses(vec![own]));
    let told = answered(&mut app, call);
    let gone = "There is no agent \u{201C}second\u{201D}, so no thread was started. Ready are: fake \u{201C}Fake agent\u{201D}.";
    assert_eq!(text(&told), gone);
}

#[test]
fn nothing_is_started_for_a_thread_that_was_removed_meanwhile() {
    let mut app = working();
    let call = app.calls(1, &slow_start(&json!({})));
    app.room.desk.remove(&[ThreadId(1)]);
    let before = threads(&app);
    looked(&mut app);
    assert_eq!(threads(&app), before);
    assert_eq!(app.answer_to(call), None);
}

#[test]
fn a_place_that_went_away_meanwhile_is_refused() {
    let mut app = working();
    let call = app.calls(1, &slow_start(&json!({ "place": { "under": 3 } })));
    app.room.desk.remove(&[ThreadId(3)]);
    let told = answered(&mut app, call);
    let gone = "There is no thread 3, so no thread was started. list_threads shows all of them.";
    assert_eq!(text(&told), gone);

    let call = app.calls(1, &slow_start(&json!({ "place": { "group": "Release" } })));
    app.room.desk.regroup(|saved| {
        let group = saved.groups[0].id;
        saved.delete_group(group);
    });
    let told = answered(&mut app, call);
    let gone = "There is no group \u{201C}Release\u{201D}, so no thread was started. There are no groups yet; create_group makes one.";
    assert_eq!(text(&told), gone);
    assert_eq!(threads(&app), 3);
}

#[test]
fn a_thread_goes_under_its_parent_where_that_is_now() {
    let mut app = working();
    let call = app.calls(1, &slow_start(&json!({ "place": { "under": 3 } })));
    app.room.desk.regroup(|saved| {
        let _ = saved.place(ThreadId(3), Place::Under(ThreadId(4)));
        saved.settle(&[ThreadId(3)]);
    });
    let told = answered(&mut app, call);
    assert!(text(&told).contains("under thread 3, which is settled."));
    let started = told["about"]["thread"].as_u64().expect("a thread");
    let parent = app.room.record(started).expect("a record").parent;
    assert_eq!(parent, Some(ThreadId(3)));
}

#[test]
fn a_thread_that_is_removed_while_it_is_read_is_not_there() {
    let mut app = working();
    let call = app.calls(1, &json!({ "kind": "readThread", "thread": 2 }));
    app.room.desk.remove(&[ThreadId(2)]);
    let told = answered(&mut app, call);
    assert_eq!(told["failed"], json!(true));
    let gone = "There is no thread 2. list_threads shows all of them.";
    assert_eq!(text(&told), gone);
}

#[test]
fn a_thread_reads_the_same_open_and_from_the_disk() {
    let mut app = working();
    app.call(&json!({ "kind": "sendMessage", "thread": 2, "text": "Count" }));
    app.update(2, said("There are three."));
    app.update(2, ended());
    let read = json!({ "kind": "readThread", "thread": 2 });
    let open = app.call(&read);
    assert!(text(&open).contains("There are three."));

    let mut app = app.restart();
    app.starts_turn("go");
    assert!(!app.room.desk.talks.contains_key(&ThreadId(2)));
    assert_eq!(app.call(&read), open);
}

#[test]
fn an_answer_of_an_old_server_does_not_reach_the_new_one() {
    let mut app = working();
    let call = app.calls(1, &slow_start(&json!({})));
    let before = threads(&app);
    let (connection, commands) = Connection::by_hand();
    app.room.desk.connection = Some(connection);
    app.room.commands = commands;
    app.room.desk.run += 1;
    looked(&mut app);
    assert_eq!(threads(&app), before + 1);
    assert_eq!(app.answer_to(call), None);
}
