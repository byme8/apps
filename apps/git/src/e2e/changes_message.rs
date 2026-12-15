use gpui::{Entity, TestAppContext};
use ui_kit_gpui::text_field::TextField;

use super::App;
use super::changes::{dirty, to_changes};
use super::launch;
use crate::ui::keys::chord;

fn focus(app: &mut App, pick: fn(&crate::ui::shell::Shell) -> Entity<TextField>) {
    app.act(|s, window, cx| pick(s).update(cx, |f, cx| f.focus(window, cx)));
}

fn summary(s: &crate::ui::shell::Shell) -> Entity<TextField> {
    s.changes.summary.clone()
}

fn body(s: &crate::ui::shell::Shell) -> Entity<TextField> {
    s.changes.body.clone()
}

#[gpui::test]
fn enter_in_the_message_adds_a_line_and_ctrl_enter_commits_it_intact(cx: &mut TestAppContext) {
    // TEST_POINT: the message and description are multi-line; Enter must edit the message rather than
    // reach the app's Enter binding, and the commit must carry subject, further lines and description.
    let repo = dirty("commit-multiline");
    let before = repo.count(&["HEAD"]);
    let mut app = launch(cx, &repo);
    to_changes(&mut app);
    focus(&mut app, summary);
    app.type_text("Edit the greeting");
    app.press("enter");
    app.type_text("Second line of the message");
    let text = app.read(|s, cx| s.changes.summary.read(cx).text().to_owned());
    assert_eq!(text, "Edit the greeting\nSecond line of the message");
    assert_eq!(repo.count(&["HEAD"]), before, "Enter committed");
    app.act(|s, _, cx| {
        s.changes
            .body
            .update(cx, |f, cx| f.set_text("Why the greeting changed.", cx));
    });
    app.settle();
    focus(&mut app, body);
    app.press("end");
    app.press("enter");
    app.type_text("More detail.");
    app.press(chord!("enter"));
    app.wait_idle();
    assert_eq!(repo.count(&["HEAD"]), before + 1);
    assert_eq!(
        repo.git(&["log", "-1", "--format=%B"]),
        "Edit the greeting\nSecond line of the message\n\nWhy the greeting changed.\nMore detail."
    );
    assert_eq!(
        repo.git(&["log", "-1", "--format=%s"]),
        "Edit the greeting Second line of the message"
    );
}

#[gpui::test]
fn ctrl_enter_commits_from_the_message_field(cx: &mut TestAppContext) {
    // TEST_POINT: Ctrl+Enter is not consumed by the multi-line field, so it reaches the commit binding.
    let repo = dirty("commit-from-message");
    let before = repo.count(&["HEAD"]);
    let mut app = launch(cx, &repo);
    to_changes(&mut app);
    focus(&mut app, summary);
    app.type_text("Committed from the message");
    app.press(chord!("enter"));
    app.wait_idle();
    assert_eq!(repo.count(&["HEAD"]), before + 1);
    assert_eq!(
        repo.git(&["log", "-1", "--format=%B"]),
        "Committed from the message"
    );
}
