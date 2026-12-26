use std::time::{Duration, Instant};

use gpui::TestAppContext;
use serde_json::json;

use super::app::launch;
use super::fixture::{Folder, ended, saved};

const LIMIT: Duration = Duration::from_millis(300);

#[gpui::test]
fn only_an_idle_thread_out_of_view_is_closed_after_its_time(cx: &mut TestAppContext) {
    // TEST_POINT: R20, memory comes back from threads nobody looks at, and no work is lost for it
    let folder = Folder::new(&saved(3, &[1]));
    let mut app = launch(cx, &folder);
    app.shell(|shell| shell.close_idle_after(LIMIT));

    app.double_click("thread \"Thread 2, Fake agent\"");
    app.starts_turn("go");
    app.double_click("thread \"Thread 3, Fake agent\"");
    app.wake();
    let left = Instant::now();
    app.click("thread \"Thread 1, Fake agent\"");
    assert_eq!(app.told("create", "thread"), [2, 3]);
    assert!(app.told("close", "thread").is_empty());

    app.wait("the idle thread is not closed", |app| {
        !app.told("close", "thread").is_empty()
    });
    assert!(left.elapsed() >= LIMIT);
    app.wait("the time does not pass", |_| left.elapsed() > LIMIT * 4);
    assert_eq!(app.told("close", "thread"), [3]);

    app.update(2, ended("endTurn"));
    app.wait("the thread that has finished is not closed", |app| {
        app.told("close", "thread") == [json!(3), json!(2)]
    });
}

#[gpui::test]
fn the_send_mode_of_one_thread_holds_in_every_open_thread(cx: &mut TestAppContext) {
    // TEST_POINT: R15, the choice belongs to the harness, so Enter does the same in all its threads
    let folder = Folder::new(&saved(2, &[1, 2]));
    let mut app = launch(cx, &folder);
    app.starts_turn("one");
    app.double_click("thread \"Thread 2, Fake agent\"");
    app.starts_turn("two");
    app.type_text("more");
    assert!(app.shows("primary button \"Queue\""));

    app.double_click("thread \"Thread 1, Fake agent, Working\"");
    app.type_text("else");
    app.click("icon button \"U+E136\"");
    app.click_on("menu Steer: send into the running turn");
    assert!(app.shows("primary button \"Steer\""));

    app.double_click("thread \"Thread 2, Fake agent, Working\"");
    assert!(app.shows("primary button \"Steer\""));
    app.press("enter");
    assert_eq!(app.told("steer", "text"), ["more"]);
}
