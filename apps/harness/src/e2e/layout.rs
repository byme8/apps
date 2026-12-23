use gpui::{Bounds, Pixels, TestAppContext, TestDispatcher, point, px, size};
use serde_json::json;
use ui_kit_gpui::snapshot_harness::text_system;

use super::app::{App, launch};
use super::fixture::{Folder, permission, saved};

const SMALLEST: (f32, f32) = (480.0, 360.0);
const COMMAND: &str = "git log --oneline --decorate --graph --all --since=2026-01-01 -- src/list docs/list.md && cargo test --workspace --all-features";

fn with_real_text(test: impl FnOnce(&TestAppContext)) {
    let cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, text_system());
    test(&cx);
    cx.run_until_parked();
    cx.quit();
    cx.run_until_parked();
}

fn assert_whole(app: &mut App, name: &str) {
    let window = Bounds::new(
        point(px(0.0), px(0.0)),
        size(px(SMALLEST.0), px(SMALLEST.1)),
    );
    let Some(shown) = app.find(name) else {
        panic!("there is no {name} in\n{}", app.shown());
    };
    let seen: Bounds<Pixels> = shown.bounds.intersect(&shown.clip).intersect(&window);
    assert_eq!(seen, shown.bounds, "{name} is cut");
}

#[test]
fn a_permission_can_be_answered_in_the_smallest_window() {
    // TEST_POINT: with its buttons cut off, the agent would wait and the user could not answer
    with_real_text(|cx| {
        let folder = Folder::new(&saved(1, &[1]));
        let mut app = launch(cx, &folder);
        app.starts_turn("go");
        let mut asked = permission(7, COMMAND);
        asked["data"]["choices"] = json!([
            { "id": "allow", "name": "Yes", "allows": true },
            { "id": "always", "name": "Yes, and allow all edits during this session", "allows": true },
            { "id": "reject", "name": "No", "allows": false },
        ]);
        app.update(1, asked);
        app.resize(SMALLEST.0, SMALLEST.1);

        assert_whole(&mut app, "primary button \"Yes\"");
        assert_whole(
            &mut app,
            "button \"Yes, and allow all edits during this session\"",
        );
        assert_whole(&mut app, "button \"No\"");
        assert_whole(&mut app, "button \"Stop\"");
    });
}

#[test]
fn a_typed_message_can_be_sent_in_the_smallest_window() {
    // TEST_POINT: Send and the model must be reachable in a window of the smallest size
    with_real_text(|cx| {
        let folder = Folder::new(&saved(1, &[1]));
        let mut app = launch(cx, &folder);
        app.resize(SMALLEST.0, SMALLEST.1);
        app.type_text("A short message");

        assert_whole(&mut app, "primary button \"Send\"");
        assert_whole(&mut app, "select \"Large\"");
    });
}

#[test]
fn a_long_first_message_can_be_sent_in_the_smallest_window() {
    // TEST_POINT: the box grows with the text, and must not push its own Send button out
    with_real_text(|cx| {
        let folder = Folder::new(&saved(1, &[1]));
        let mut app = launch(cx, &folder);
        app.resize(SMALLEST.0, SMALLEST.1);
        for _ in 0..12 {
            app.type_text("A line of a longer message");
            app.press("shift-enter");
        }

        assert_whole(&mut app, "primary button \"Send\"");
        assert_whole(&mut app, "select \"Large\"");
    });
}
