use serde_json::json;

use super::turn;
use crate::desk::tests::hand::launch;
use crate::desk::timers::Purpose;
use crate::thread::ThreadId;

const NOTE: &str = "Sent 2 earlier entries of this conversation to Fake agent.";

#[test]
fn a_lost_session_is_replaced_by_one_that_gets_the_conversation() {
    let mut app = launch(1, &[1], |_| {});
    turn(&mut app, "the word is walrus", "noted");
    let mut app = app.restart();
    app.hand.loses_sessions = true;

    app.sends("which word?");

    assert_eq!(app.told("resume", "session"), [json!("session-1")]);
    assert_eq!(app.told("create", "thread"), [json!(1)]);
    let context = app.told("prompt", "context");
    let context = context[0].as_str().expect("a context");
    assert!(context.contains("the word is walrus") && context.contains("noted"));
    assert!(app.room.said_by(1).contains(&NOTE.to_string()));
    app.room.is_due(Purpose::SaveTalk(ThreadId(1)));
    let app = app.restart();
    assert!(app.room.said_by(1).contains(&NOTE.to_string()));
}
