use gpui::TestAppContext;

use super::fixture::Repo;
use super::launch;
use crate::ui::changes::{Group, RowKey};
use crate::ui::dialogs::Dialog;
use crate::ui::keys::{Down, Up};
use gpui::{point, px};

#[gpui::test]
fn escape_closes_dialogs_pickers_menus_and_the_switcher(cx: &mut gpui::TestAppContext) {
    // TEST_POINT: Escape must dismiss whichever overlay is open, one at a time, without side effects.
    let repo = Repo::new("escape");
    let mut app = launch(cx, &repo);

    app.act(|s, window, cx| s.open_cleanup(window, cx));
    assert!(app.read(|s, _| s.ops.dialog.is_some()));
    app.press("escape");
    assert!(app.read(|s, _| s.ops.dialog.is_none()));

    app.act(|s, window, cx| s.open_flow(window, cx));
    assert!(app.read(|s, _| matches!(s.ops.dialog, Some(Dialog::Flow))));
    app.press("escape");
    assert!(app.read(|s, _| s.ops.dialog.is_none()));

    app.act(|s, window, cx| s.open_picker(window, cx));
    assert!(app.read(|s, _| s.chrome.picker.is_some()));
    app.press("escape");
    assert!(app.read(|s, _| s.chrome.picker.is_none()));

    app.act(|s, window, cx| s.open_branch_actions(point(px(0.0), px(40.0)), window, cx));
    assert!(app.menu_open());
    app.press("escape");
    assert!(!app.menu_open());

    app.act(|s, window, cx| s.open_repo_switch(window, cx));
    assert!(app.read(|s, _| s.switcher.is_some()));
    app.press("escape");
    assert!(app.read(|s, _| s.switcher.is_none()));
    assert_eq!(repo.git(&["branch", "--show-current"]), "main");
}

#[gpui::test]
fn arrows_move_through_the_changes_list_and_enter_stages(cx: &mut gpui::TestAppContext) {
    // TEST_POINT: Up/Down must walk every row, group headers included; Enter toggles the staged state of the selection.
    let repo = super::changes::dirty("keys-changes");
    let mut app = launch(cx, &repo);
    super::changes::to_changes(&mut app);
    let sel = |app: &mut super::App| app.read(|s, _| s.changes.sel.clone());
    let key = |group, path: &str| {
        Some(RowKey {
            group,
            path: path.into(),
        })
    };
    app.press("down");
    assert_eq!(sel(&mut app), key(Group::Staged, ""));
    app.press("down");
    assert_eq!(sel(&mut app), key(Group::Staged, "greeting.txt"));
    app.press("down");
    assert_eq!(sel(&mut app), key(Group::Changes, ""));
    app.press("down");
    assert_eq!(sel(&mut app), key(Group::Changes, "config.json"));
    app.press("down");
    app.press("down");
    assert_eq!(sel(&mut app), key(Group::Untracked, "new_file.txt"));
    app.press("up");
    assert_eq!(sel(&mut app), key(Group::Untracked, ""));
    app.press("home");
    assert_eq!(sel(&mut app), key(Group::Staged, ""));
    app.press("end");
    assert_eq!(sel(&mut app), key(Group::Untracked, "new_file.txt"));

    app.press("enter");
    app.wait_idle();
    assert!(
        repo.git(&["diff", "--cached", "--name-only"])
            .contains("new_file.txt")
    );
}

#[gpui::test]
fn arrow_keys_move_the_compare_file_selection(cx: &mut TestAppContext) {
    let repo = Repo::new("keys");
    let mut app = launch(cx, &repo);
    app.open_compare("refs/heads/main", "refs/heads/feature/greetings");
    let order: Vec<String> =
        app.compare(|c, _| c.probe_files().into_iter().map(|f| f.path).collect());

    app.cx.dispatch_action(Down);
    app.cx.dispatch_action(Down);
    assert_eq!(
        app.compare(|c, _| c.probe_cursor_path()),
        Some(order[0].clone())
    );
    assert_eq!(
        app.compare(|c, _| c.probe_selected()),
        Some(order[0].clone())
    );

    app.cx.dispatch_action(Down);
    assert_eq!(
        app.compare(|c, _| c.probe_selected()),
        Some(order[1].clone())
    );

    app.cx.dispatch_action(Up);
    assert_eq!(
        app.compare(|c, _| c.probe_cursor_path()),
        Some(order[0].clone())
    );
    assert_eq!(
        app.compare(|c, _| c.probe_selected()),
        Some(order[0].clone())
    );
}
