use gpui::TestAppContext;

use super::app::{App, launch};
use super::fixture::{Folder, permission, read_tool, saved};

fn shows(app: &mut App, title: &str) -> bool {
    app.shows(&format!("pressable \"{title}\""))
}

fn read(app: &mut App, name: &str, status: &str) {
    let path = format!("/project/{name}");
    app.update(1, read_tool(name, &path, status, "fn main() {}"));
}

#[gpui::test]
fn a_run_opens_by_a_click_and_stays_open_when_it_grows(cx: &mut TestAppContext) {
    // TEST_POINT: D28, a run the user reads must not fold up under them with the agent's next call
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("go");
    read(&mut app, "a.rs", "completed");
    read(&mut app, "b.rs", "completed");
    assert!(shows(&mut app, "Read 2 files"));
    assert!(!shows(&mut app, "Read /project/a.rs"));

    app.click("pressable \"Read 2 files\"");
    assert!(shows(&mut app, "Read /project/a.rs"));

    read(&mut app, "c.rs", "completed");
    assert!(shows(&mut app, "Read 3 files"));
    assert!(shows(&mut app, "Read /project/a.rs"));
    assert!(shows(&mut app, "Read /project/c.rs"));

    app.click("pressable \"Read 3 files\"");
    assert!(!shows(&mut app, "Read /project/a.rs"));
}

#[gpui::test]
fn a_failed_call_and_an_asked_one_stay_in_sight(cx: &mut TestAppContext) {
    // TEST_POINT: D28, what went wrong and what the user is asked about is never behind a folded line
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("go");
    read(&mut app, "a.rs", "completed");
    read(&mut app, "b.rs", "completed");
    read(&mut app, "gone.rs", "failed");
    app.update(1, permission(7, "cargo test"));

    assert!(shows(&mut app, "Read 2 files"));
    assert!(shows(&mut app, "Read /project/gone.rs"));
    assert!(shows(&mut app, "cargo test"));
}
