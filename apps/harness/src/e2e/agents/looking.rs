use std::time::Duration;

use gpui::TestAppContext;
use serde_json::{Value, json};

use super::turn;
use crate::e2e::app::launch;
use crate::e2e::fixture::{Folder, read_tool, saved, text};
use crate::thread::ThreadId;

const REMOVE: &str = "primary button \"Remove\"";
const LATER: Duration = Duration::from_millis(100);
const MORE_THAN_AT_ONCE: usize = 1_200_000;

fn search(words: &str) -> Value {
    json!({ "event": "lookUp", "data": {
        "lookup": 5,
        "what": { "kind": "search", "words": words },
    }})
}

#[gpui::test]
fn a_look_up_is_answered_from_its_own_thread_only(cx: &mut TestAppContext) {
    // TEST_POINT: R11, an agent never reads another thread
    let folder = Folder::new(&saved(2, &[1, 2]));
    let mut app = launch(cx, &folder);
    app.double_click("thread \"Thread 2, Fake agent\"");
    app.starts_turn("walrus of the other thread");
    app.update(2, crate::e2e::fixture::ended("endTurn"));
    app.double_click("thread \"Thread 1, Fake agent\"");
    turn(&mut app, "walrus of this thread", "noted");
    app.starts_turn("look it up");

    app.update(1, search("walrus"));

    let found = app.told("found", "text");
    let [Value::String(found)] = &found[..] else {
        panic!("{found:?}");
    };
    assert!(found.contains("walrus of this thread"), "{found}");
    assert!(!found.contains("other thread"), "{found}");
    assert_eq!(app.told("found", "lookup"), [json!(5)]);
}

#[gpui::test]
fn removing_the_thread_while_the_agent_waits_ends_the_turn(cx: &mut TestAppContext) {
    // TEST_POINT: stage 05, a search that still runs must not outlive or block the removal
    let folder = Folder::new(&saved(2, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("walrus");
    app.update(1, text("Looking."));
    let output = "x".repeat(MORE_THAN_AT_ONCE);
    app.update(1, read_tool("big", "a.rs", "completed", &output));
    app.hand.update(ThreadId(1), search("walrus"));
    app.settle();
    assert!(app.told("found", "text").is_empty(), "the search is over");

    app.click("thread \"Thread 1, Fake agent, Working\"");
    app.press("shift-f10");
    app.click_on("menu Remove…");
    app.click(REMOVE);
    app.pass(LATER);

    assert_eq!(app.told("close", "thread"), [json!(1)]);
    assert!(app.told("found", "text").is_empty());
    assert!(app.shows("thread \"Thread 2, Fake agent\""));
    assert!(!app.shown().contains("Thread 1"));
}
