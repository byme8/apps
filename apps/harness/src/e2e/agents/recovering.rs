use gpui::TestAppContext;
use serde_json::json;

use super::{said, turn};
use crate::e2e::app::launch;
use crate::e2e::fixture::{Folder, saved};

const NOTE: &str = "Sent 2 earlier entries of this conversation to Fake agent.";

#[gpui::test]
fn a_lost_session_is_replaced_by_one_that_gets_the_conversation(cx: &mut TestAppContext) {
    // TEST_POINT: stage 03, the agent forgot and still knows, and the note stays
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    turn(&mut app, "the word is walrus", "noted");
    let mut app = app.restart(cx, &folder);
    app.hand.loses_sessions = true;

    app.type_text("which word?");
    app.press("enter");

    assert_eq!(app.told("resume", "session"), [json!("session-1")]);
    assert_eq!(app.told("create", "thread"), [json!(1)]);
    let context = app.told("prompt", "context");
    let context = context[0].as_str().expect("a context");
    assert!(context.contains("the word is walrus") && context.contains("noted"));
    assert!(said(&mut app).contains(&NOTE.to_string()));
    let mut app = app.restart(cx, &folder);
    assert!(said(&mut app).contains(&NOTE.to_string()));
}
