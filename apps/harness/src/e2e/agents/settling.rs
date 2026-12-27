use gpui::TestAppContext;
use serde_json::{Value, json};

use super::turn;
use crate::e2e::app::{App, launch};
use crate::e2e::fixture::{Folder, ended, permission, saved};
use crate::store::record::Saved;
use crate::thread::ThreadId;

const NONE: &str = "pressable \"Settled, no threads\"";
const ONE: &str = "pressable \"Settled, 1 thread\"";
const TWO: &str = "pressable \"Settled, 2 threads\"";

const SETTLE: &str = if cfg!(target_os = "macos") {
    "cmd-shift-s"
} else {
    "ctrl-shift-s"
};

fn settles(app: &mut App, row: &str) {
    app.click(&format!("thread \"{row}\""));
    app.press(SETTLE);
}

fn with_two_below() -> Saved {
    let mut start = saved(3, &[1]);
    for below in &mut start.threads[1..] {
        below.parent = Some(ThreadId(1));
    }
    start
}

fn works(app: &mut App, thread: u64) {
    app.double_click(&format!("thread \"Thread {thread}, Fake agent\""));
    app.starts_turn("go");
}

fn call(app: &mut App, what: Value) -> Value {
    let call = json!({ "event": "harnessCall", "data": { "call": 1, "what": what } });
    app.update(1, call);
    app.hand.heard("called").pop().expect("an answer")
}

#[gpui::test]
fn a_thread_is_settled_only_when_its_agent_has_finished(cx: &mut TestAppContext) {
    // TEST_POINT: R29, work must not go on out of sight
    let folder = Folder::new(&saved(2, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("go");

    settles(&mut app, "Thread 1, Fake agent, Working");
    assert!(app.shows(NONE), "{}", app.shown());

    app.update(1, permission(1, "ls"));
    settles(&mut app, "Thread 1, Fake agent, Waiting for you");
    assert!(app.shows(NONE), "{}", app.shown());

    app.press("escape");
    app.click("thread \"Thread 2, Fake agent\"");
    app.update(
        1,
        json!({ "event": "permissionClosed", "data": { "request": 1 } }),
    );
    app.update(1, ended("endTurn"));
    settles(&mut app, "Thread 1, Fake agent, Finished");
    assert!(app.shows(ONE), "{}", app.shown());
}

#[gpui::test]
fn settling_all_leaves_a_working_thread_in_the_list(cx: &mut TestAppContext) {
    // TEST_POINT: R29 with R23, one choice for a tree must not put away what works in it
    let folder = Folder::new(&with_two_below());
    let mut app = launch(cx, &folder);
    works(&mut app, 2);

    settles(&mut app, "Thread 1, Fake agent");
    app.click("primary button \"Settle 2\"");

    assert!(app.shows(TWO), "{}", app.shown());
    assert!(app.shows("thread \"Thread 2, Fake agent, Working\""));
}

#[gpui::test]
fn a_thread_that_starts_work_while_the_dialog_asks_stays(cx: &mut TestAppContext) {
    // TEST_POINT: R29, the answer is given about what was true when the dialog opened
    let folder = Folder::new(&with_two_below());
    let mut app = launch(cx, &folder);
    turn(&mut app, "go", "done");
    settles(&mut app, "Thread 1, Fake agent, Finished");

    app.update(
        1,
        json!({ "event": "background", "data": { "working": true } }),
    );
    app.click("primary button \"Settle all 3\"");

    assert!(app.shows(TWO), "{}", app.shown());
    assert!(app.shows("thread \"Thread 1, Fake agent, Working\""));
}

#[gpui::test]
fn a_thread_that_finishes_while_the_dialog_asks_stays(cx: &mut TestAppContext) {
    // TEST_POINT: R29, the dialog said that it stays
    let folder = Folder::new(&with_two_below());
    let mut app = launch(cx, &folder);
    works(&mut app, 2);
    settles(&mut app, "Thread 1, Fake agent");

    app.update(2, ended("endTurn"));
    app.click("primary button \"Settle 2\"");

    assert!(app.shows(TWO), "{}", app.shown());
    assert!(app.shows("thread \"Thread 2, Fake agent\""));
}

#[gpui::test]
fn an_agent_does_not_settle_its_thread_while_the_user_is_asked(cx: &mut TestAppContext) {
    // TEST_POINT: R29, a request that is open already would not bring the thread back
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("go");
    app.update(1, permission(1, "ls"));

    let own = call(&mut app, json!({ "kind": "settleThread" }));

    assert_eq!(own["failed"], json!(true), "{own}");
    assert!(app.shows(NONE), "{}", app.shown());
}

#[gpui::test]
fn an_agent_settles_its_own_working_thread_and_no_other(cx: &mut TestAppContext) {
    // TEST_POINT: R29, the exception lets an agent put its thread aside as its last step
    let folder = Folder::new(&saved(3, &[1]));
    let mut app = launch(cx, &folder);
    works(&mut app, 2);
    works(&mut app, 1);

    let refused = call(&mut app, json!({ "kind": "settleThread", "thread": 2 }));
    assert_eq!(refused["failed"], json!(true), "{refused}");
    assert!(app.shows(NONE), "{}", app.shown());

    let own = call(&mut app, json!({ "kind": "settleThread" }));
    assert_eq!(own["failed"], json!(false), "{own}");
    app.update(1, ended("endTurn"));
    assert!(app.shows(ONE), "{}", app.shown());
}

#[gpui::test]
fn an_agent_is_told_which_threads_below_stay(cx: &mut TestAppContext) {
    // TEST_POINT: R29, an agent must not report as settled what is still in the list
    let mut start = saved(4, &[1]);
    start.threads[2].parent = Some(ThreadId(2));
    start.threads[3].parent = Some(ThreadId(2));
    let folder = Folder::new(&start);
    let mut app = launch(cx, &folder);
    works(&mut app, 3);
    works(&mut app, 1);

    let all = json!({ "kind": "settleThread", "thread": 2, "below": true });
    let told = call(&mut app, all);

    let text = told["text"].as_str().expect("a text");
    assert!(text.contains("Thread 3 below it is working"), "{text}");
    assert!(app.shows(TWO), "{}", app.shown());
}
