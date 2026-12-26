use gpui::{TestAppContext, point, px};
use serde_json::{Value, json};

use super::app::{App, SECONDARY, launch};
use super::fixture::{Folder, saved};

const LARGE: &str = "select \"Large\"";
const SMALL: &str = "select \"Small\"";
const SEARCH: &str = "Search models";

fn awake(cx: &TestAppContext, folder: &Folder) -> App {
    let mut app = launch(cx, folder);
    app.wake();
    app
}

fn chosen(app: &mut App) -> Vec<Value> {
    app.settle();
    app.hand.heard("setOption")
}

fn set(thread: u64, option: &str, value: &str) -> Value {
    json!({ "thread": thread, "option": option, "value": value })
}

fn is_open(app: &mut App) -> bool {
    app.field(SEARCH).is_some()
}

fn assert_closed(app: &mut App) {
    assert!(!is_open(app));
    app.type_text("typed");
    assert_eq!(app.message(), "typed");
}

#[gpui::test]
fn a_model_and_an_effort_are_picked_by_click(cx: &mut TestAppContext) {
    // TEST_POINT: D16, both choices of one visit to the picker reach the agent
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = awake(cx, &folder);

    app.click(LARGE);
    assert!(is_open(&mut app));
    app.click("model \"Small\"");
    app.click("effort \"High\"");

    let expected = [set(1, "model", "small"), set(1, "effort", "high")];
    assert_eq!(chosen(&mut app), expected);
    assert!(app.shows(SMALL));
}

#[gpui::test]
fn a_model_is_picked_by_search_and_enter(cx: &mut TestAppContext) {
    // TEST_POINT: Enter picks the match and sends no message
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = awake(cx, &folder);

    app.click(LARGE);
    app.type_text("tin");
    assert_eq!(app.field(SEARCH).as_deref(), Some("tin"));
    assert!(!app.shows("model \"Small\""));
    app.press("enter");

    assert_eq!(chosen(&mut app), [set(1, "model", "tiny")]);
    assert!(app.told("prompt", "text").is_empty());
}

#[gpui::test]
fn a_model_is_picked_by_its_shortcut(cx: &mut TestAppContext) {
    // TEST_POINT: the number drawn on a row is the row it picks
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = awake(cx, &folder);

    app.click(LARGE);
    app.press(&format!("{SECONDARY}-2"));

    assert_eq!(chosen(&mut app), [set(1, "model", "small")]);
}

#[gpui::test]
fn a_choice_goes_to_the_thread_it_was_opened_in(cx: &mut TestAppContext) {
    // TEST_POINT: the model of one thread must not change with the model of another
    let folder = Folder::new(&saved(2, &[1, 2]));
    let mut app = awake(cx, &folder);
    app.double_click("thread \"Thread 2, Fake agent\"");
    app.wake();

    app.click(LARGE);
    app.click("model \"Small\"");
    app.press("escape");

    assert_eq!(chosen(&mut app), [set(2, "model", "small")]);
    assert!(app.shows(SMALL));
    app.double_click("thread \"Thread 1, Fake agent\"");
    assert!(app.shows(LARGE));
}

#[gpui::test]
fn a_refused_choice_goes_back(cx: &mut TestAppContext) {
    // TEST_POINT: the control must name the model the agent really uses
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = awake(cx, &folder);
    app.hand.refuses_options = true;

    app.click(LARGE);
    app.click("model \"Small\"");

    assert_eq!(chosen(&mut app), [set(1, "model", "small")]);
    assert!(app.shows(LARGE));
    assert!(!app.shows(SMALL));
    assert!(app.shown().contains("model \"Large\" checked"));
}

#[gpui::test]
fn escape_closes_the_picker_and_the_box_has_the_focus(cx: &mut TestAppContext) {
    // TEST_POINT: after a look at the models the user types on without a click
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = awake(cx, &folder);

    app.click(LARGE);
    app.press("escape");

    assert_closed(&mut app);
}

#[gpui::test]
fn a_click_outside_closes_the_picker(cx: &mut TestAppContext) {
    // TEST_POINT: the click only closes the picker, and the box has the focus
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = awake(cx, &folder);

    app.click(LARGE);
    app.click_at(point(px(640.0), px(80.0)), 1);

    assert_closed(&mut app);
}

#[gpui::test]
fn a_second_click_on_the_control_closes_the_picker(cx: &mut TestAppContext) {
    // TEST_POINT: the second click must not close the picker and open it again
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = awake(cx, &folder);

    app.click(LARGE);
    assert!(is_open(&mut app));
    app.click(LARGE);

    assert_closed(&mut app);
}
