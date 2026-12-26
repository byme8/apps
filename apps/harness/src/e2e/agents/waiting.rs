use gpui::TestAppContext;
use serde_json::json;

use crate::e2e::app::{App, launch};
use crate::e2e::fixture::{Folder, saved};
use crate::store::record::Saved;
use crate::thread::ThreadId;
use crate::thread::message::{Message, Sender};

const SEND_NEXT: &str = "row action \"Send next\"";
const RETRY: &str = "primary button \"Retry\"";
const STEER_NOW: &str = "quiet button \"Steer now\"";

fn queued(message: Message, at: usize) -> Saved {
    let mut start = saved(2, &[1]);
    start.threads[at].unsent.queue.push(message);
    start
}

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

fn loses_its_session(app: &mut App) {
    let failed = json!({ "event": "failed", "data": {
        "kind": "agent",
        "message": "The agent broke off.",
        "detail": "",
        "sessionEnded": true,
    }});
    app.update(1, failed);
}

#[gpui::test]
fn retry_does_not_repeat_an_agent_message_that_was_taken(cx: &mut TestAppContext) {
    // TEST_POINT: work that another agent asked for must not be done twice after a crash
    let folder = Folder::new(&queued(from_agent("start three threads"), 0));
    let mut app = launch(cx, &folder);
    app.click(SEND_NEXT);
    assert_eq!(app.told("prompt", "thread"), [1]);

    loses_its_session(&mut app);
    app.click(RETRY);
    assert_eq!(app.told("prompt", "thread"), [1]);

    app.click(SEND_NEXT);
    assert_eq!(app.told("prompt", "thread"), [1, 1]);
}

fn asked_for_threads(app: &mut App) -> usize {
    let told = app.told("prompt", "text").into_iter();
    told.chain(app.told("steer", "text"))
        .filter(|text| text.to_string().contains("start three threads"))
        .count()
}

fn steers_an_agent_message(app: &mut App) -> String {
    app.starts_turn("go");
    app.click(STEER_NOW);
    let steered = app.told("steer", "uuid");
    steered[0]
        .as_str()
        .expect("the id of the message")
        .to_string()
}

#[gpui::test]
fn retry_does_not_repeat_an_agent_message_that_was_steered(cx: &mut TestAppContext) {
    // TEST_POINT: a steered message was taken too, and only the agent can say whether it read it
    let folder = Folder::new(&queued(from_agent("start three threads"), 0));
    let mut app = launch(cx, &folder);
    steers_an_agent_message(&mut app);

    loses_its_session(&mut app);
    app.click(RETRY);
    assert_eq!(asked_for_threads(&mut app), 1);

    app.click(SEND_NEXT);
    assert_eq!(asked_for_threads(&mut app), 2);
}

#[gpui::test]
fn a_steered_agent_message_that_was_read_leaves_the_queue_with_retry(cx: &mut TestAppContext) {
    // TEST_POINT: what the agent has read must not stay on offer
    let folder = Folder::new(&queued(from_agent("start three threads"), 0));
    let mut app = launch(cx, &folder);
    let read = steers_an_agent_message(&mut app);

    loses_its_session(&mut app);
    app.hand.read = vec![read];
    app.click(RETRY);

    assert_eq!(asked_for_threads(&mut app), 1);
    assert!(!app.shows(SEND_NEXT), "{}", app.shown());
}

#[gpui::test]
fn a_steered_agent_message_is_not_repeated_after_a_restart(cx: &mut TestAppContext) {
    // TEST_POINT: the doubt outlives the app, the user's next message must not send it again
    let folder = Folder::new(&queued(from_agent("start three threads"), 0));
    let mut app = launch(cx, &folder);
    let read = steers_an_agent_message(&mut app);

    let mut app = app.restart(cx, &folder);
    app.hand.read = vec![read];
    app.type_text("go on");
    app.press("enter");

    assert_eq!(asked_for_threads(&mut app), 0);
    assert!(!app.shows(SEND_NEXT), "{}", app.shown());
}

#[gpui::test]
fn retry_sends_an_agent_message_that_was_not_taken(cx: &mut TestAppContext) {
    // TEST_POINT: stage 02 step 5, a message no agent has got goes out with Retry
    let folder = Folder::new(&queued(from_agent("start three threads"), 0));
    let mut app = launch(cx, &folder);
    app.hand.refuses_prompts = true;
    app.click(SEND_NEXT);
    app.hand.refuses_prompts = false;

    app.click(RETRY);

    assert_eq!(app.told("prompt", "thread"), [1, 1]);
}

#[gpui::test]
fn a_thread_with_a_held_message_is_marked_open_or_not(cx: &mut TestAppContext) {
    // TEST_POINT: the mark tells what waits for the user, so a look at the thread must not end it
    let folder = Folder::new(&queued(Message::plain("not sent yet"), 1));
    let mut app = launch(cx, &folder);
    let waits = "thread \"Thread 2, Fake agent, Waiting for you\"";
    assert!(app.shows(waits), "{}", app.shown());

    app.click(waits);

    assert!(app.shows(waits), "{}", app.shown());
}
