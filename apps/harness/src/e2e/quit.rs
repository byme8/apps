use std::time::Duration;

use gpui::TestAppContext;
use serde_json::json;

use super::app::{App, SECONDARY, launch};
use super::fixture::{Folder, ended, saved, text};
use crate::thread::ThreadId;

const STOP_AND_QUIT: &str = "primary button \"Stop and quit\"";
const ASKED: &str = "Quit Harness?\nThese threads are still working. Quitting stops them.\nThread 1 — harness-e2e-project";
const UNSENT: &str = "Ще не надіслано";
const SAVED_AFTER: Duration = Duration::from_millis(500);
const LONGEST_STOP: Duration = Duration::from_secs(3);

fn quit(app: &mut App) {
    app.press(&format!("{SECONDARY}-q"));
}

fn has_stopped(app: &mut App) -> bool {
    app.settle();
    !app.hand.heard("shutdown").is_empty()
}

fn is_saved(folder: &Folder) -> bool {
    let saved = folder.saved();
    let thread = saved.threads.iter().find(|record| record.id == ThreadId(1));
    thread.is_some_and(|record| record.unsent.text == UNSENT)
}

fn working(cx: &TestAppContext, folder: &Folder) -> App {
    let mut app = launch(cx, folder);
    app.starts_turn("go");
    app.type_text(UNSENT);
    app
}

#[gpui::test]
fn harness_quits_at_once_when_nothing_works(cx: &mut TestAppContext) {
    // TEST_POINT: R17, no question without a reason, and the text written a moment ago is kept
    let folder = Folder::new(&saved(2, &[1]));
    let mut app = launch(cx, &folder);
    app.type_text(UNSENT);

    quit(&mut app);

    assert!(!app.shows(STOP_AND_QUIT));
    assert!(has_stopped(&mut app));
    assert!(is_saved(&folder));
}

#[gpui::test]
fn closing_the_window_follows_the_same_rule(cx: &mut TestAppContext) {
    // TEST_POINT: R17, the close button must not end a working thread behind the question's back
    let folder = Folder::new(&saved(2, &[1]));
    let mut app = working(cx, &folder);
    assert!(!app.cx.simulate_close());
    assert!(app.spells(ASKED));
    app.click("button \"Cancel\"");

    app.update(1, ended("endTurn"));
    assert!(app.cx.simulate_close());
    assert!(has_stopped(&mut app));
    assert!(is_saved(&folder));
}

#[gpui::test]
fn cancel_keeps_the_working_thread_and_the_text(cx: &mut TestAppContext) {
    // TEST_POINT: R17, the question names the working thread, and Cancel stops nothing
    let folder = Folder::new(&saved(2, &[1]));
    let mut app = working(cx, &folder);

    quit(&mut app);
    assert!(app.spells(ASKED));
    app.click("button \"Cancel\"");

    assert!(!app.spells(ASKED));
    assert!(!has_stopped(&mut app));
    assert!(app.told("interrupt", "thread").is_empty());
    app.update(1, text("Still here."));
    assert!(app.shows("thread \"Thread 1, Fake agent, Working\""));
    assert_eq!(app.message(), UNSENT);
    app.pass(SAVED_AFTER);
    app.wait("the unsent text is not saved", |_| is_saved(&folder));
}

#[gpui::test]
fn confirming_stops_the_threads_before_the_quit(cx: &mut TestAppContext) {
    // TEST_POINT: R17, the agent hears the stop and can end its turn before its server goes
    let folder = Folder::new(&saved(2, &[1]));
    let mut app = working(cx, &folder);

    quit(&mut app);
    app.click(STOP_AND_QUIT);
    assert_eq!(app.told("interrupt", "thread"), [json!(1)]);
    assert!(!has_stopped(&mut app));

    app.update(1, ended("cancelled"));
    assert!(has_stopped(&mut app));
    assert!(is_saved(&folder));
}

#[gpui::test]
fn an_agent_that_does_not_stop_does_not_hold_the_quit(cx: &mut TestAppContext) {
    // TEST_POINT: R17, a hanging agent must not make Harness impossible to quit
    let folder = Folder::new(&saved(2, &[1]));
    let mut app = working(cx, &folder);

    quit(&mut app);
    app.click(STOP_AND_QUIT);
    assert!(!has_stopped(&mut app));
    app.pass(LONGEST_STOP);

    assert!(has_stopped(&mut app));
    assert!(is_saved(&folder));
}
