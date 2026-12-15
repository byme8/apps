use std::sync::Arc;

use gpui::TestAppContext;

use super::fake_ops::Threads;
use super::harness::{inside, launch};

// TEST_POINT: marking is the app's core gesture; the batch button must appear inside the marked list when a row is marked and be gone when it is unmarked. The button's label text is not readable from a test.
#[gpui::test]
fn space_marks_and_unmarks_the_row(cx: &mut TestAppContext) {
    let mut app = launch(cx, Arc::default(), Threads::default().spawner());
    app.press("down down");
    assert!(app.marked().is_empty());
    assert_eq!(app.bounds("marked delete"), None);

    app.press("space");
    assert_eq!(app.marked(), ["cache.bin"]);
    let button = app
        .bounds("marked delete")
        .expect("no batch button after marking");
    let list = app.inspected("marked list");
    assert_eq!(list.len(), 1);
    assert!(
        inside(button, list[0]),
        "the batch button {button:?} is outside the marked list {:?}",
        list[0]
    );

    app.press("space");
    assert!(app.marked().is_empty());
    assert_eq!(app.bounds("marked delete"), None);
}
