use gpui::TestAppContext;

use super::{queued, said};
use crate::e2e::app::{App, SECONDARY, launch};
use crate::e2e::fixture::{Folder, saved};

const STOP: &str = "button \"Stop\"";
const STOP_AND_QUIT: &str = "primary button \"Stop and quit\"";

fn waiting(cx: &TestAppContext, folder: &Folder, text: &str) -> App {
    let mut app = launch(cx, folder);
    app.hand.holds_openings = true;
    app.type_text(text);
    app.press("enter");
    assert_eq!(app.message(), "");
    assert_eq!(said(&mut app, 1), [text]);
    app
}

#[gpui::test]
fn a_message_that_waits_for_the_agent_can_be_stopped_queued_behind_and_holds_the_quit(
    cx: &mut TestAppContext,
) {
    // TEST_POINT: R12, a waiting message counts as work, so nothing drops it silently
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = waiting(cx, &folder, "one");

    app.type_text("two");
    app.press("enter");
    assert_eq!(queued(&mut app, 1), ["two"]);

    app.press(&format!("{SECONDARY}-q"));
    assert!(app.shows(STOP_AND_QUIT), "{}", app.shown());
    app.click("button \"Cancel\"");
    assert!(app.hand.heard("shutdown").is_empty());

    app.click(STOP);
    assert_eq!(app.message(), "one");
    assert!(said(&mut app, 1).is_empty());
    assert_eq!(queued(&mut app, 1), ["two"]);
    app.hand.open_held();
    app.settle();
    assert!(app.told("prompt", "text").is_empty());
}

#[gpui::test]
fn a_message_that_was_waiting_at_the_end_is_back_above_the_unsent_text_once(
    cx: &mut TestAppContext,
) {
    // TEST_POINT: R4, a message the agent never got is not lost, and not doubled at later starts
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = waiting(cx, &folder, "ok");
    app.type_text("look into it");

    let mut app = app.restart(cx, &folder);
    assert_eq!(app.message(), "ok\nlook into it");
    assert!(said(&mut app, 1).is_empty());

    let mut app = app.restart(cx, &folder);
    assert_eq!(app.message(), "ok\nlook into it");
    assert!(said(&mut app, 1).is_empty());
    assert!(app.told("create", "thread").is_empty());
}
