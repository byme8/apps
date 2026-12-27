use gpui::{ClipboardItem, TestAppContext, point, px};
use serde_json::{Value, json};

use crate::e2e::app::{App, launch};
use crate::e2e::fixture::{Folder, saved};

const COPY: &str = "icon button \"U+E1CA\"";
const COPIED: &str = "icon button \"U+E182\"";

fn text(id: &str, text: &str) -> Value {
    json!({ "event": "text", "data": { "messageId": id, "text": text } })
}

fn clipboard(app: &mut App) -> Option<String> {
    let item = app.cx.update(|_, cx| cx.read_from_clipboard());
    item.and_then(|item| item.text())
}

#[gpui::test]
fn the_last_reply_of_a_turn_is_copied_as_it_was_written(cx: &mut TestAppContext) {
    // TEST_POINT: the copied answer keeps its Markdown, and there is no button before it is whole
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("go");
    app.update(1, text("one", "I will look."));
    app.update(
        1,
        json!({ "event": "tool", "data": {
            "id": "tool-1", "title": "Read it", "kind": "read", "status": "completed"
        } }),
    );
    app.update(1, text("two", "It is **done**.\n\n- a\n- b\n"));
    assert!(!app.shows(COPY), "{}", app.shown());

    app.update(
        1,
        json!({ "event": "turnEnded", "data": { "reason": "endTurn" } }),
    );
    app.click(COPY);

    let copied = clipboard(&mut app);
    assert_eq!(copied.as_deref(), Some("It is **done**.\n\n- a\n- b"));
    assert!(app.shows(COPIED), "{}", app.shown());
}

#[gpui::test]
fn the_users_own_message_can_be_selected_and_copied(cx: &mut TestAppContext) {
    // TEST_POINT: text in the conversation is selectable, not only the replies
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("remember");
    let old = ClipboardItem::new_string("old".to_string());
    app.cx.update(|_, cx| cx.write_to_clipboard(old));
    let field = app.place("text field \"Message\" = \"\"");
    let composer = app.find("text field \"Message\" = \"\"").expect("it");
    let right = composer.bounds.right();
    let copy = if cfg!(target_os = "macos") {
        "cmd-c"
    } else {
        "ctrl-c"
    };

    for y in (70..f32::from(field.y) as i32 - 60).step_by(10) {
        app.click_at(point(right - px(20.0), px(y as f32)), 2);
        app.press(copy);
        if clipboard(&mut app).as_deref() != Some("old") {
            break;
        }
    }

    assert_eq!(clipboard(&mut app).as_deref(), Some("remember"));
}
