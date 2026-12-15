use std::sync::Arc;

use gpui::TestAppContext;

use super::fake_ops::Threads;
use super::harness::{App, launch};
use super::probe::picked;
use crate::state::SortMode;

// TEST_POINT: the header is a hand-built control, so only a real mouse click on its laid-out bounds proves it still cycles the sort; the header's wording is not readable from a test, so the sort mode is read from state.
#[gpui::test]
fn header_click_cycles_the_sort(cx: &mut TestAppContext) {
    let mut app = launch(cx, Arc::default(), Threads::default().spawner());
    let click_header = |app: &mut App| {
        let header = app.inspected("column header")[0];
        app.click(header.center());
    };

    assert_eq!(app.sort(0), SortMode::Size);
    click_header(&mut app);
    assert_eq!(app.sort(0), SortMode::Name);
    assert_eq!(
        app.names(0),
        ["archive.zip", "cache.bin", "logs", "media", "notes.txt"]
    );

    click_header(&mut app);
    assert_eq!(app.sort(0), SortMode::Modified);
    assert_eq!(
        app.names(0),
        ["notes.txt", "logs", "archive.zip", "media", "cache.bin"]
    );

    click_header(&mut app);
    assert_eq!(app.sort(0), SortMode::Size);
    assert_eq!(
        app.names(0),
        ["media", "cache.bin", "logs", "archive.zip", "notes.txt"]
    );
}

// TEST_POINT: Ctrl+S must re-sort only the column that holds the cursor and keep the cursor on the same item.
#[gpui::test]
fn command_s_cycles_the_sort_of_the_focused_column(cx: &mut TestAppContext) {
    let mut app = launch(cx, Arc::default(), Threads::default().spawner());
    app.press("down right");
    let root_order = app.names(0);

    app.press_command("s");
    assert_eq!(app.sort(1), SortMode::Name);
    assert_eq!(app.names(1), ["photo.jpg", "raw", "video.mp4"]);
    assert_eq!(app.selection(), picked(&["media", "video.mp4"]));
    assert_eq!(app.names(0), root_order);
    assert_eq!(app.sort(0), SortMode::Size);

    app.press_command("s");
    assert_eq!(app.sort(1), SortMode::Modified);

    app.press_command("s");
    assert_eq!(app.sort(1), SortMode::Size);
    assert_eq!(app.names(1), ["video.mp4", "raw", "photo.jpg"]);
}
