use gpui::{KeyUpEvent, Keystroke, TestAppContext, point, px};

use super::changes::{dirty, key, to_changes};
use super::fixture::Repo;
use super::{App, launch};
use crate::ui::changes::Group;
use crate::ui::dialogs::Dialog;

fn unstaged(repo: &Repo) -> bool {
    std::fs::read_to_string(repo.path().join("config.json"))
        .unwrap()
        .contains("unstaged")
}

fn on_changes_list(app: &mut App) -> bool {
    app.act(|s, window, _| s.changes.focus.is_focused(window))
}

fn press_button(app: &mut App) {
    app.press("enter");
    app.cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("enter").unwrap(),
    });
    app.cx.run_until_parked();
}

fn closed(app: &mut App) -> bool {
    app.read(|s, _| s.ops.dialog.is_none())
}

fn ask_discard(app: &mut App) {
    to_changes(app);
    assert!(on_changes_list(app));
    app.act(|s, window, cx| s.discard_change(&key(Group::Changes, "config.json"), window, cx));
    app.settle();
    assert!(app.read(|s, _| matches!(s.ops.dialog, Some(Dialog::Confirm { .. }))));
    assert!(!on_changes_list(app));
}

#[gpui::test]
fn enter_confirms_a_dialog_with_a_default_button(cx: &mut TestAppContext) {
    // TEST_POINT: a non-destructive confirm takes Enter as its main action.
    let repo = Repo::new("dialog-enter");
    let mut app = launch(cx, &repo);
    let index = app.read(|s, _| {
        s.log
            .commits
            .iter()
            .position(|c| c.subject == "Add new feature and drop old file")
            .unwrap()
    });
    app.act(|s, window, cx| s.open_log_menu(index, point(px(0.0), px(40.0)), window, cx));
    app.menu_pick(1);
    app.settle();
    assert!(app.read(|s, _| matches!(&s.ops.dialog, Some(Dialog::Confirm { confirm, .. }) if confirm == "Cherry-pick")));
    app.press("enter");
    app.wait_idle();
    assert!(closed(&mut app));
    assert_eq!(
        repo.subjects(&["-1"]),
        ["Add new feature and drop old file"]
    );
}

#[gpui::test]
fn escape_cancels_and_focus_returns_to_the_changes_list(cx: &mut TestAppContext) {
    // TEST_POINT: Escape dismisses a destructive confirm without acting and gives focus back to the pane that opened it.
    let repo = dirty("dialog-escape");
    let mut app = launch(cx, &repo);
    ask_discard(&mut app);
    app.press("escape");
    app.settle();
    assert!(closed(&mut app));
    assert!(unstaged(&repo));
    assert!(on_changes_list(&mut app));
}

#[gpui::test]
fn enter_in_a_destructive_dialog_presses_cancel(cx: &mut TestAppContext) {
    // TEST_POINT: a destructive dialog has no default button; focus starts on Cancel, so Enter cancels.
    let repo = dirty("dialog-no-default");
    let mut app = launch(cx, &repo);
    ask_discard(&mut app);
    press_button(&mut app);
    app.settle();
    assert!(closed(&mut app));
    assert!(unstaged(&repo));
    assert!(on_changes_list(&mut app));
}

#[gpui::test]
fn closing_the_branch_picker_returns_focus_to_the_changes_list(cx: &mut TestAppContext) {
    // TEST_POINT: the picker records the focused pane when it opens and gives focus back to it on close.
    let repo = dirty("picker-focus");
    let mut app = launch(cx, &repo);
    to_changes(&mut app);
    assert!(on_changes_list(&mut app));
    app.act(|s, window, cx| s.open_picker(window, cx));
    assert!(!on_changes_list(&mut app));
    app.press("escape");
    app.settle();
    assert!(app.read(|s, _| s.chrome.picker.is_none()));
    assert!(on_changes_list(&mut app));
}

#[gpui::test]
fn discard_confirmed_from_the_keyboard_returns_focus_to_the_changes_list(cx: &mut TestAppContext) {
    // TEST_POINT: Tab moves from Cancel to the action, Enter presses it, and focus lands back on the Changes list.
    let repo = dirty("dialog-discard");
    let mut app = launch(cx, &repo);
    ask_discard(&mut app);
    app.press("tab");
    press_button(&mut app);
    app.wait_idle();
    app.settle();
    assert!(closed(&mut app));
    assert!(!unstaged(&repo));
    assert!(on_changes_list(&mut app));
}
