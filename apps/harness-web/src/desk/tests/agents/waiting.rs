use serde_json::json;

use crate::desk::Note;
use crate::desk::talk::Fate;
use crate::desk::tests::LONGEST_WAIT;
use crate::desk::tests::fixture::failed;
use crate::desk::tests::hand::{App, launch};
use crate::link::intent::Intent;
use crate::link::threads::Mark;
use crate::thread::ThreadId;
use crate::thread::message::{Message, Sender};

const WORK: &str = "start three threads";

fn from_agent(text: &str) -> Message {
    let from = Sender {
        thread: ThreadId(2),
        title: "Thread 2".to_string(),
    };
    Message {
        from: Some(from),
        ..Message::plain(text)
    }
}

fn queued() -> App {
    launch(2, &[1], |saved| {
        saved.threads[0].unsent.queue.push(from_agent(WORK));
    })
}

fn waiting(app: &App) -> usize {
    app.room.talk_of(1).thread.queue().messages().count()
}

fn sends_next(app: &mut App) {
    app.room.desk.with_thread(ThreadId(1), |talk| {
        talk.thread.queue_mut().release();
        talk.go_on_with_queue(Fate::Starts);
    });
    app.settle();
}

fn retries(app: &mut App) {
    app.does(Intent::Retry { thread: 1 });
}

fn loses_its_session(app: &mut App) {
    app.update(1, failed("The agent broke off.", true));
}

fn asked_for_threads(app: &App) -> usize {
    let told = app.told("prompt", "text").into_iter();
    told.chain(app.told("steer", "text"))
        .filter(|text| text.to_string().contains(WORK))
        .count()
}

fn steers_an_agent_message(app: &mut App) -> String {
    app.starts_turn("go");
    app.room.desk.with_thread(ThreadId(1), |talk| {
        talk.go_on_with_queue(Fate::Steered { is_asked: false });
    });
    app.settle();
    let steered = app.told("steer", "uuid");
    let id = steered[0].as_str().expect("the id of the message");
    id.to_string()
}

#[test]
fn retry_does_not_repeat_an_agent_message_that_was_taken() {
    let mut app = queued();
    sends_next(&mut app);
    assert_eq!(app.told("prompt", "thread"), [1]);

    loses_its_session(&mut app);
    retries(&mut app);
    assert_eq!(app.told("prompt", "thread"), [1]);

    sends_next(&mut app);
    assert_eq!(app.told("prompt", "thread"), [1, 1]);
}

#[test]
fn retry_does_not_repeat_an_agent_message_that_was_steered() {
    let mut app = queued();
    steers_an_agent_message(&mut app);

    loses_its_session(&mut app);
    retries(&mut app);
    assert_eq!(asked_for_threads(&app), 1);

    sends_next(&mut app);
    assert_eq!(asked_for_threads(&app), 2);
}

#[test]
fn a_steered_agent_message_that_was_read_leaves_the_queue_with_retry() {
    let mut app = queued();
    let read = steers_an_agent_message(&mut app);

    loses_its_session(&mut app);
    app.hand.read = vec![read];
    retries(&mut app);

    assert_eq!(asked_for_threads(&app), 1);
    assert_eq!(waiting(&app), 0);
}

#[test]
fn a_steered_agent_message_is_not_repeated_after_a_restart() {
    let mut app = queued();
    let read = steers_an_agent_message(&mut app);

    let mut app = app.restart();
    app.hand.read = vec![read];
    app.sends("go on");

    assert_eq!(app.told("prompt", "text"), ["go on"]);
    assert_eq!(asked_for_threads(&app), 0);
    assert_eq!(waiting(&app), 0);
}

#[test]
fn retry_sends_an_agent_message_that_was_not_taken() {
    let mut app = queued();
    app.hand.refuses_prompts = true;
    sends_next(&mut app);
    app.hand.refuses_prompts = false;

    retries(&mut app);

    assert_eq!(app.told("prompt", "thread"), [1, 1]);
}

#[test]
fn a_thread_with_a_held_message_is_marked_open_or_not() {
    let held = Message::plain("not sent yet");
    let mut app = launch(2, &[1], |saved| saved.threads[1].unsent.queue.push(held));
    assert_eq!(app.mark(2), Mark::Held);

    app.does(Intent::Open { thread: 2 });

    assert_eq!(app.mark(2), Mark::Held);
    assert!(app.told("prompt", "thread").is_empty());
}

#[test]
fn retry_sends_what_waits_in_a_thread_that_could_not_be_read() {
    let mut app = launch(2, &[1], |_| {});
    app.room.desk.open_talk(ThreadId(2));
    let _read = app.room.notes.recv_timeout(LONGEST_WAIT);
    app.room.note(Note::Kept {
        thread: ThreadId(2),
        kept: Box::new(Err("The disk is gone.".to_string())),
    });
    app.starts_turn("go");

    let told = app.call(&json!({ "kind": "sendMessage", "thread": 2, "text": WORK }));
    let text = told["text"].as_str().expect("a text");
    assert!(text.contains("the conversation there cannot be read"));
    assert_eq!(asked_for_threads(&app), 0);

    app.does(Intent::Retry { thread: 2 });
    assert_eq!(asked_for_threads(&app), 1);
}
