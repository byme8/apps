use std::time::Duration;

use gpui::TestAppContext;

use super::{pane, said};
use crate::e2e::app::{App, launch};
use crate::e2e::fixture::{Folder, ended, saved, text};
use crate::ui::shell::Shell;

const LIMIT: Duration = Duration::from_millis(300);
const KEPT_IN_MEMORY: u64 = 10;

fn idle_thread(cx: &TestAppContext, folder: &Folder) -> App {
    let mut app = launch(cx, folder);
    app.shell(|shell| shell.close_idle_after(LIMIT));
    app.double_click("thread \"Thread 2, Fake agent\"");
    app.starts_turn("go");
    app.update(2, text("Reply."));
    app.update(2, ended("endTurn"));
    app
}

fn leave(app: &mut App) {
    app.click("thread \"Thread 1, Fake agent\"");
    app.wait("the idle thread is not closed", |app| {
        !app.told("close", "thread").is_empty()
    });
}

#[gpui::test]
fn an_idle_thread_out_of_view_is_dropped_when_it_can_be_read_again(cx: &mut TestAppContext) {
    // TEST_POINT: R20, memory comes back once the database holds the conversation
    let folder = Folder::new(&saved(KEPT_IN_MEMORY + 1, &[1]));
    let mut app = idle_thread(cx, &folder);

    leave(&mut app);
    assert!(pane(&mut app, 2, |_| ()).is_some());
    for other in 3..=KEPT_IN_MEMORY + 1 {
        app.click(&format!("thread \"Thread {other}, Fake agent\""));
    }

    app.wait("the thread is still held", |app| {
        pane(app, 2, |_| ()).is_none()
    });
}

#[gpui::test]
fn while_nothing_is_saved_an_idle_thread_keeps_its_conversation(cx: &mut TestAppContext) {
    // TEST_POINT: R18, without a database the memory holds the only copy of the conversation
    let folder = Folder::new(&saved(2, &[1]));
    let mut app = idle_thread(cx, &folder);
    app.shell(|shell: &mut Shell| shell.stop_saving());

    leave(&mut app);

    assert_eq!(said(&mut app, 2), ["go", "Reply."]);
}
