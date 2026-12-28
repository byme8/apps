use serde_json::json;

use crate::desk::talk::{Fate, Told};
use crate::desk::tests::fixture::{failed, permission};
use crate::desk::tests::hand::{App, launch};
use crate::desk::tests::support::ended;
use crate::desk::tests::{MAIN, Room};
use crate::link::threads::Mark;
use crate::store::record::Saved;
use crate::thread::ThreadId;
use crate::thread::message::Message;

fn settled(room: &Room) -> Vec<u64> {
    let settled = room.desk.store.saved().settled_threads();
    let mut settled: Vec<u64> = settled.iter().map(|record| record.id.0).collect();
    settled.sort_unstable();
    settled
}

fn below(saved: &mut Saved, parent: u64, threads: &[u64]) {
    let threads = threads.iter().map(|thread| ThreadId(*thread));
    let threads: Vec<ThreadId> = threads.collect();
    for record in &mut saved.threads {
        if threads.contains(&record.id) {
            record.parent = Some(ThreadId(parent));
        }
    }
}

fn settles_itself(app: &mut App) {
    let own = app.call(&json!({ "kind": "settleThread" }));
    assert_eq!(own["failed"], json!(false), "{own}");
    assert_eq!(settled(&app.room), [1]);
}

#[test]
fn an_agent_does_not_settle_its_thread_while_the_user_is_asked() {
    let mut app = launch(1, &[1], |_| {});
    app.starts_turn("go");
    app.update(1, permission(1, "ls"));

    let own = app.call(&json!({ "kind": "settleThread" }));

    assert_eq!(own["failed"], json!(true), "{own}");
    assert!(settled(&app.room).is_empty());
}

#[test]
fn an_agent_settles_its_own_working_thread_and_no_other() {
    let mut app = launch(3, &[1], |_| {});
    app.works(2);
    app.works(1);

    let refused = app.call(&json!({ "kind": "settleThread", "thread": 2 }));
    assert_eq!(refused["failed"], json!(true), "{refused}");
    assert!(settled(&app.room).is_empty());

    settles_itself(&mut app);
    app.update(1, ended());
    assert_eq!(settled(&app.room), [1]);
    assert_eq!(app.room.open(), Some(1));
}

#[test]
fn an_agent_is_told_which_threads_below_stay() {
    let mut app = launch(4, &[1], |saved| below(saved, 2, &[3, 4]));
    app.works(3);
    app.works(1);

    let all = json!({ "kind": "settleThread", "thread": 2, "below": true });
    let told = app.call(&all);

    let text = told["text"].as_str().expect("a text");
    assert!(text.contains("Thread 3 below it is working"), "{text}");
    assert_eq!(settled(&app.room), [2, 4]);
}

#[test]
fn a_request_and_a_failure_bring_a_settled_thread_back() {
    let mut app = launch(1, &[1], |_| {});
    app.starts_turn("go");
    settles_itself(&mut app);
    app.update(1, permission(1, "ls"));
    assert!(settled(&app.room).is_empty());

    app.update(
        1,
        json!({ "event": "permissionClosed", "data": { "request": 1 } }),
    );
    settles_itself(&mut app);
    app.update(1, failed("The agent broke off.", true));
    assert!(settled(&app.room).is_empty());
}

#[test]
fn a_message_of_the_user_brings_a_settled_thread_back() {
    let mut app = launch(1, &[1], |_| {});
    app.starts_turn("go");
    settles_itself(&mut app);
    app.room.desk.with_thread(ThreadId(1), |talk| {
        talk.thread.queue_mut().push(Message::plain("Also this"));
        talk.go_on_with_queue(Fate::Steered { is_asked: false });
    });
    app.settle();
    assert_eq!(app.told("steer", "text"), ["Also this"]);
    assert!(settled(&app.room).is_empty());

    settles_itself(&mut app);
    app.update(1, ended());
    app.sends("And that");
    assert!(settled(&app.room).is_empty());
}

#[test]
fn nothing_brings_a_thread_back_while_harness_quits() {
    let mut app = launch(1, &[1], |_| {});
    app.starts_turn("go");
    settles_itself(&mut app);
    app.room.desk.leave(flume::bounded(1).0);
    app.room
        .desk
        .with_thread(ThreadId(1), |talk| talk.told.push(Told::Stirred));
    app.room.desk.hear_touched();
    assert_eq!(settled(&app.room), [1]);
}

#[test]
fn the_user_settles_only_what_rests_and_leaves_it() {
    let mut app = launch(4, &[1], |saved| {
        below(saved, 1, &[2, 3]);
        saved.threads[2].unseen = true;
    });
    app.works(2);
    app.room.goes_to(4);
    app.room.goes_to(1);

    let threads = [ThreadId(1), ThreadId(2), ThreadId(3)];
    app.room.desk.settle_threads(MAIN, &threads);
    app.settle();

    assert_eq!(settled(&app.room), [1, 3]);
    assert!(!app.room.record(3).expect("a record").unseen);
    assert_eq!(app.room.open(), Some(4));
    assert_eq!(app.mark(2), Mark::Working);

    app.room.desk.bring_back(ThreadId(1));
    assert!(settled(&app.room).is_empty());
}

#[test]
fn a_thread_that_holds_a_message_is_not_active() {
    let held = Message::plain("not sent yet");
    let app = launch(2, &[1], |saved| saved.threads[1].unsent.queue.push(held));
    assert!(!app.room.desk.is_active(ThreadId(2)));
}
