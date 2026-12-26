use gpui::{TestAppContext, px};
use serde_json::json;

use super::app::launch;
use super::fixture::{Folder, ended, saved};

const REMOVE: &str = "primary button \"Remove\"";
const REMOVE_ASKED: &str = "Remove this thread?\nThread 1 is still working. Removing stops it.\nIts conversation is erased for good.\nThread 1 — harness-e2e-project";

fn row(id: u64) -> String {
    format!("thread \"Thread {id}, Fake agent\"")
}

#[gpui::test]
fn a_working_thread_is_removed_only_after_a_question(cx: &mut TestAppContext) {
    // TEST_POINT: Remove stops the agent, so a slip of the mouse must not do it
    let folder = Folder::new(&saved(2, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("go");
    let working = "thread \"Thread 1, Fake agent, Working\"";

    app.click(working);
    app.press("shift-f10");
    app.click_on("menu Remove…");
    assert!(app.spells(REMOVE_ASKED));
    app.click("button \"Cancel\"");
    assert!(!app.spells(REMOVE_ASKED));
    assert!(app.shows(working));
    assert!(app.told("interrupt", "thread").is_empty());

    app.press("shift-f10");
    app.click_on("menu Remove…");
    app.click(REMOVE);
    assert_eq!(app.told("interrupt", "thread"), [json!(1)]);
    assert_eq!(app.told("close", "thread"), [json!(1)]);
    assert!(!app.shown().contains("Thread 1"));
    assert!(app.shows(&row(2)));
}

#[gpui::test]
fn the_active_thread_is_open_after_a_restart(cx: &mut TestAppContext) {
    // TEST_POINT: the next message must go to the thread the user left, not to the first one
    let folder = Folder::new(&saved(3, &[1]));
    let mut app = launch(cx, &folder);
    app.double_click(&row(2));
    app.starts_turn("go");
    app.update(2, ended("endTurn"));

    let mut app = app.restart(cx, &folder);

    assert!(app.shows("title \"Thread 2\""));
    assert!(app.told("resume", "session").is_empty());
    app.type_text("go on");
    assert_eq!(app.told("resume", "session"), [json!("session-2")]);
    app.press("enter");
    assert_eq!(app.told("prompt", "thread"), [json!(2)]);
}

#[gpui::test]
fn the_menu_key_in_a_long_list_acts_on_the_marked_thread(cx: &mut TestAppContext) {
    // TEST_POINT: the menu must open at the marked row after the list has scrolled, and remove that thread
    let folder = Folder::new(&saved(40, &[40]));
    let mut app = launch(cx, &folder);
    app.click(&row(40));
    assert!(!app.shows(&row(1)));

    app.press("end");
    let marked = app.find(&row(1)).expect("the last thread on screen").bounds;
    app.press("shift-f10");
    let menu = app.bounds("menu panel []").expect("the menu of the row");
    assert!(menu.top() <= marked.bottom() + px(8.0) && menu.bottom() <= px(800.0));
    assert!(menu.bottom() >= marked.top() - px(8.0) && menu.left() < marked.right());

    app.click_on("menu Remove");
    assert!(!app.shows(&row(1)));
    app.press("end");
    assert!(app.shows(&row(2)));
}
