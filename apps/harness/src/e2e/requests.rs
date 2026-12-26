use std::time::Duration;

use gpui::TestAppContext;
use serde_json::{Value, json};

use super::app::{App, launch};
use super::fixture::{Folder, permission, question, saved};

const YES: &str = "primary button \"Yes\"";
const NO: &str = "button \"No\"";
const NEXT_REQUEST: &str = "icon button \"U+E13A\"";
const DECLINE: &str = "icon button \"U+E4F6\"";
const FIRST: &str = "Which colour?";
const SECOND: &str = "Which size?";
const HEAD: &str = "pressable \"Choice: Which colour?\"";

fn own_answer(app: &mut App, question: &str) -> Option<String> {
    app.field(&format!("Your own answer to: {question}"))
}

fn sent(app: &mut App, method: &str) -> Vec<Value> {
    app.settle();
    app.hand.heard(method)
}

fn asked(cx: &TestAppContext, folder: &Folder, questions: &[&str]) -> App {
    let mut app = launch(cx, folder);
    app.starts_turn("go");
    app.update(1, question(9, questions));
    app
}

#[gpui::test]
fn a_permission_is_answered_by_a_click(cx: &mut TestAppContext) {
    // TEST_POINT: R8, the choice clicked reaches the agent once, for the request it was asked with
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("go");
    app.update(1, permission(7, "cargo test"));

    app.click(YES);

    let answer = json!({ "thread": 1, "request": 7, "choice": "allow" });
    assert_eq!(sent(&mut app, "answer"), [answer]);
    assert!(!app.shows(YES));
}

#[gpui::test]
fn two_requests_are_each_answered_to_their_own_id(cx: &mut TestAppContext) {
    // TEST_POINT: an answer given after an arrow must not go to the request shown before it
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("go");
    app.update(1, permission(7, "cargo test"));
    app.update(1, permission(8, "rm -r build"));
    assert!(app.shows("pressable \"Permission: Allow running this command? cargo test\""));

    app.click(NEXT_REQUEST);
    assert!(app.shows("pressable \"Permission: Allow running this command? rm -r build\""));
    app.click(NO);
    app.click(YES);

    let answers = [
        json!({ "thread": 1, "request": 8, "choice": "reject" }),
        json!({ "thread": 1, "request": 7, "choice": "allow" }),
    ];
    assert_eq!(sent(&mut app, "answer"), answers);
}

#[gpui::test]
fn a_question_takes_a_digit_an_own_answer_and_a_step_back(cx: &mut TestAppContext) {
    // TEST_POINT: R9, each answer is kept while the user goes forward and back between questions
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = asked(cx, &folder, &[FIRST, SECOND]);

    app.press("alt-2");
    app.pass(Duration::from_millis(250));
    app.type_text("Середній");
    assert_eq!(own_answer(&mut app, SECOND).as_deref(), Some("Середній"));

    app.click("button \"Back\"");
    assert_eq!(own_answer(&mut app, FIRST).as_deref(), Some(""));
    app.click("primary button \"Next question\"");
    assert_eq!(own_answer(&mut app, SECOND).as_deref(), Some("Середній"));
    assert!(sent(&mut app, "reply").is_empty());
    app.press("enter");

    let answers = json!([{ "labels": ["Second"] }, { "labels": [], "other": "Середній" }]);
    let reply = json!({ "thread": 1, "request": 9, "answers": answers });
    assert_eq!(sent(&mut app, "reply"), [reply]);
    assert_eq!(own_answer(&mut app, SECOND), None);
}

#[gpui::test]
fn a_digit_typed_in_the_own_answer_is_text(cx: &mut TestAppContext) {
    // TEST_POINT: "2" at the start of an own answer must not pick the second choice instead
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = asked(cx, &folder, &[FIRST]);

    app.press("2");
    assert_eq!(own_answer(&mut app, FIRST).as_deref(), Some("2"));
    app.click("primary button \"Submit\"");

    let answers = json!([{ "labels": [], "other": "2" }]);
    let reply = json!({ "thread": 1, "request": 9, "answers": answers });
    assert_eq!(sent(&mut app, "reply"), [reply]);
}

#[gpui::test]
fn a_digit_alone_picks_a_choice_outside_a_text_field(cx: &mut TestAppContext) {
    // TEST_POINT: the number drawn beside a choice works by itself when nothing is being typed
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = asked(cx, &folder, &[FIRST]);

    app.press("tab 2");
    assert_eq!(own_answer(&mut app, FIRST).as_deref(), Some(""));
    app.click("primary button \"Submit\"");

    let answers = json!([{ "labels": ["Second"] }]);
    let reply = json!({ "thread": 1, "request": 9, "answers": answers });
    assert_eq!(sent(&mut app, "reply"), [reply]);
}

#[gpui::test]
fn a_question_can_be_declined(cx: &mut TestAppContext) {
    // TEST_POINT: Decline ends the wait of the agent, it does not only hide the panel
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = asked(cx, &folder, &[FIRST]);

    app.click(DECLINE);

    let reply = json!({ "thread": 1, "request": 9, "answers": null });
    assert_eq!(sent(&mut app, "reply"), [reply]);
    assert!(!app.shows(HEAD));
}

#[gpui::test]
fn a_question_does_not_take_the_text_being_typed(cx: &mut TestAppContext) {
    // TEST_POINT: a question that arrives in the middle of a word leaves the box and the focus as they are
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("go");
    app.type_text("then ru");
    app.update(1, question(9, &[FIRST]));

    assert!(app.shows(HEAD));
    assert_eq!(own_answer(&mut app, FIRST), None);
    app.type_text("n 2");
    assert_eq!(app.message(), "then run 2");

    app.click(HEAD);
    assert_eq!(own_answer(&mut app, FIRST).as_deref(), Some(""));
    app.click(DECLINE);
    assert_eq!(app.message(), "then run 2");
}

#[gpui::test]
fn an_unfinished_answer_waits_while_another_thread_is_shown(cx: &mut TestAppContext) {
    // TEST_POINT: R9, switching threads in the middle of an answer loses nothing and answers nothing
    let folder = Folder::new(&saved(2, &[1, 2]));
    let mut app = asked(cx, &folder, &[FIRST, SECOND]);
    app.press("alt-1");
    app.pass(Duration::from_millis(250));
    app.type_text("Wide");

    app.double_click("thread \"Thread 2, Fake agent\"");
    assert_eq!(own_answer(&mut app, SECOND), None);
    app.type_text("hello");
    assert_eq!(app.message(), "hello");
    app.double_click("thread \"Thread 1, Fake agent, Waiting for you\"");

    assert_eq!(own_answer(&mut app, SECOND).as_deref(), Some("Wide"));
    app.press("enter");
    let answers = json!([{ "labels": ["First"] }, { "labels": [], "other": "Wide" }]);
    let reply = json!({ "thread": 1, "request": 9, "answers": answers });
    assert_eq!(sent(&mut app, "reply"), [reply]);
}
