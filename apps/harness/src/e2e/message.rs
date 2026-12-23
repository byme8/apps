use gpui::TestAppContext;
use serde_json::json;

use super::app::launch;
use super::fixture::{Folder, saved};

const SEND: &str = "primary button \"Send\"";
const QUEUE: &str = "primary button \"Queue\"";
const STEER: &str = "primary button \"Steer\"";
const NOT_TAKEN: &str = "text field \"Waiting message\"";

#[gpui::test]
fn enter_sends_and_shift_enter_breaks_the_line(cx: &mut TestAppContext) {
    // TEST_POINT: R3, what the agent receives is the text as typed, and the box is empty after it
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);

    app.type_text("first");
    app.press("shift-enter");
    app.type_text("second");
    assert_eq!(app.message(), "first\nsecond");
    assert!(app.told("prompt", "text").is_empty());

    app.press("enter");
    assert_eq!(app.told("prompt", "text"), ["first\nsecond"]);
    assert_eq!(app.told("prompt", "thread"), [1]);
    assert_eq!(app.message(), "");
}

#[gpui::test]
fn an_empty_message_is_not_sent(cx: &mut TestAppContext) {
    // TEST_POINT: a turn must not start by an Enter or a click with nothing to say
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);

    app.press("enter");
    app.type_text("  ");
    app.press("enter");
    app.click("primary button \"Send\" disabled");

    assert!(app.told("prompt", "text").is_empty());
    assert!(!app.shows(SEND));
}

#[gpui::test]
fn enter_in_a_turn_queues_until_the_turn_ends(cx: &mut TestAppContext) {
    // TEST_POINT: R14, in the queue mode the second message leaves only after the first turn
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("one");

    app.type_text("two");
    assert!(app.shows(QUEUE));
    app.press("enter");
    assert_eq!(app.told("prompt", "text"), ["one"]);
    assert!(app.told("steer", "text").is_empty());
    assert_eq!(app.message(), "");

    app.update(1, super::fixture::ended("endTurn"));
    assert_eq!(app.told("prompt", "text"), ["one", "two"]);
}

#[gpui::test]
fn enter_in_a_turn_steers_when_the_harness_is_set_to_it(cx: &mut TestAppContext) {
    // TEST_POINT: R15, the choice saved for the harness decides what Enter does in a turn
    let mut start = saved(1, &[1]);
    let mode = serde_json::from_value(json!("steer")).expect("a send mode");
    start.send_mode.insert("fake".to_string(), mode);
    let folder = Folder::new(&start);
    let mut app = launch(cx, &folder);
    app.starts_turn("one");

    app.type_text("two");
    assert!(app.shows(STEER));
    app.press("enter");

    assert_eq!(app.told("steer", "text"), ["two"]);
    assert_eq!(app.told("prompt", "text"), ["one"]);
    assert_eq!(app.message(), "");
}

#[gpui::test]
fn a_refused_prompt_is_back_in_the_box(cx: &mut TestAppContext) {
    // TEST_POINT: what the user wrote is never lost to an agent that does not take it
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.hand.refuses_prompts = true;

    app.type_text("Знайди помилку");
    app.press("enter");

    assert_eq!(app.told("prompt", "text"), ["Знайди помилку"]);
    assert_eq!(app.message(), "Знайди помилку");
    assert!(!app.shown().contains(NOT_TAKEN));
}
