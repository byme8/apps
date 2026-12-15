use std::sync::Arc;

use gpui::TestAppContext;

use super::fake_ops::{FakeOps, Threads};
use super::fixture::in_fixture;
use super::harness::launch;
use super::probe::picked;
use super::{COLUMNS_OPEN, LOG_FILES, PAGE_ROWS};

// TEST_POINT: the column browser is the whole app; if Right/Left stop opening and closing columns nothing else is reachable by keyboard.
#[gpui::test]
fn arrows_enter_a_folder_and_come_back(cx: &mut TestAppContext) {
    let mut app = launch(cx, Arc::default(), Threads::default().spawner());
    assert_eq!(
        app.names(0),
        ["media", "cache.bin", "logs", "archive.zip", "notes.txt"]
    );
    assert_eq!(app.selection(), picked(&[""]));

    app.press("down");
    assert_eq!(app.selection(), picked(&["media", ""]));
    assert_eq!(app.names(1), ["video.mp4", "raw", "photo.jpg"]);

    app.press("right");
    assert_eq!(app.selection(), picked(&["media", "video.mp4"]));

    app.press("down");
    assert_eq!(app.selection(), picked(&["media", "raw", ""]));
    assert_eq!(app.names(2), ["clip.mov"]);

    app.press("left");
    assert_eq!(app.selection(), picked(&["media", ""]));

    app.press("down");
    assert_eq!(app.selection(), picked(&["cache.bin"]));
}

// TEST_POINT: a page is measured from the live viewport, so this pins PAGE_ROWS at the fixed window size and checks the cursor row stays inside the column viewport after each page; Ctrl+Page is the only way to the ends on keyboards without Home/End.
#[gpui::test]
fn page_keys_move_a_page_and_command_page_keys_jump_to_the_ends(cx: &mut TestAppContext) {
    let mut app = launch(cx, Arc::default(), Threads::default().spawner());
    app.press("down down down right");
    app.advance(COLUMNS_OPEN);
    assert_eq!(app.selection(), picked(&["logs", "log-00.txt"]));
    assert_eq!(app.state(|s| s.page_rows), PAGE_ROWS);
    let log = |index: usize| format!("log-{index:02}.txt");

    app.press("pagedown");
    assert_eq!(app.cursor(), log(PAGE_ROWS));
    app.assert_cursor_on_screen(1);

    app.press("pagedown");
    assert_eq!(app.cursor(), log(2 * PAGE_ROWS));
    app.assert_cursor_on_screen(1);

    app.press("pageup");
    assert_eq!(app.cursor(), log(PAGE_ROWS));
    app.assert_cursor_on_screen(1);

    app.press_command("pagedown");
    assert_eq!(app.cursor(), log(LOG_FILES - 1));
    app.assert_cursor_on_screen(1);

    app.press("pagedown");
    assert_eq!(app.cursor(), log(LOG_FILES - 1));

    app.press_command("pageup");
    assert_eq!(app.cursor(), log(0));
    app.assert_cursor_on_screen(1);

    app.press("pageup");
    assert_eq!(app.cursor(), log(0));
}

// TEST_POINT: Enter would launch the system file manager; this proves the call goes through the swappable ops and carries the focused path.
#[gpui::test]
fn enter_reveals_the_focused_item_through_the_ops(cx: &mut TestAppContext) {
    let ops = Arc::<FakeOps>::default();
    let mut app = launch(cx, ops.clone(), Threads::default().spawner());
    app.press("down enter");
    assert_eq!(*ops.revealed.lock().unwrap(), [in_fixture("media")]);
    assert!(ops.opened.lock().unwrap().is_empty());
}
