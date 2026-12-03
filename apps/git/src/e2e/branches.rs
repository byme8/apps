use gpui::{TestAppContext, point, px};

use super::fixture::Repo;
use super::launch;
use crate::ui::dialogs::Dialog;

fn open_branch_menu(app: &mut super::App, name: &str) {
    let key = app.read(|s, _| {
        s.branch_rows
            .iter()
            .find(|r| r.leaf.as_ref().is_some_and(|l| l.name == name))
            .map(|r| r.key.clone())
    });
    let key = key.unwrap_or_else(|| panic!("{name} has a row"));
    app.act(|s, window, cx| s.open_branch_menu(&key, point(px(0.0), px(40.0)), window, cx));
    assert!(app.menu_open());
}

fn local_branches(repo: &Repo) -> Vec<String> {
    repo.git(&["branch", "--format=%(refname:short)"])
        .lines()
        .map(str::to_string)
        .collect()
}

#[gpui::test]
fn branch_menu_checks_out_the_branch(cx: &mut TestAppContext) {
    // TEST_POINT: the Checkout entry sits after Show in log and Compare; it must switch HEAD and the title.
    let repo = Repo::new("bm-checkout");
    let mut app = launch(cx, &repo);
    open_branch_menu(&mut app, "release");
    app.menu_pick(3);
    app.wait_idle();
    assert_eq!(repo.git(&["branch", "--show-current"]), "release");
    assert_eq!(app.read(|s, _| s.head_label()), "release");
}

#[gpui::test]
fn branch_menu_deletes_a_merged_branch(cx: &mut TestAppContext) {
    // TEST_POINT: a merged branch is deleted straight away, without a confirmation.
    let repo = Repo::new("bm-delete-merged");
    let mut app = launch(cx, &repo);
    open_branch_menu(&mut app, "release");
    app.menu_pick(4);
    app.wait_idle();
    assert!(!local_branches(&repo).contains(&"release".to_string()));
    assert_eq!(app.note(), Some(("Deleted branch release.".into(), false)));
    assert!(app.read(|s, _| s.ops.dialog.is_none()));
}

#[gpui::test]
fn deleting_an_unmerged_branch_is_refused_until_delete_anyway(cx: &mut TestAppContext) {
    // TEST_POINT: git -d refuses an unmerged branch; only the confirmed second step may use -D.
    let repo = Repo::new("bm-delete-unmerged");
    let mut app = launch(cx, &repo);
    open_branch_menu(&mut app, "feature/greetings");
    app.menu_pick(4);
    app.wait_idle();
    assert!(local_branches(&repo).contains(&"feature/greetings".to_string()));
    let (text, error) = app.note().unwrap();
    assert!(error && text.contains("not fully merged"), "{text}");
    assert!(app.read(|s, _| matches!(&s.ops.dialog,
        Some(Dialog::Confirm { confirm, .. }) if confirm == "Delete anyway")));
    app.confirm();
    assert!(!local_branches(&repo).contains(&"feature/greetings".to_string()));
    assert_eq!(
        app.note(),
        Some(("Deleted branch feature/greetings.".into(), false))
    );
}

#[gpui::test]
fn branch_menu_deletes_a_branch_from_the_remote(cx: &mut TestAppContext) {
    // TEST_POINT: Delete from remote asks first, then pushes the deletion to the (local bare) remote.
    let (bare, seed, local) = Repo::remote_pair("bm-delete-remote");
    seed.git(&["push", "-q", "origin", "main:topic"]);
    local.git(&["fetch", "-q"]);
    let mut app = launch(cx, &local);
    open_branch_menu(&mut app, "origin/topic");
    app.menu_pick(4);
    assert!(app.read(|s, _| matches!(&s.ops.dialog,
        Some(Dialog::Confirm { confirm, .. }) if confirm == "Delete from remote")));
    assert!(bare.git(&["branch"]).contains("topic"));
    app.confirm();
    assert!(!bare.git(&["branch"]).contains("topic"));
    assert_eq!(
        app.note(),
        Some(("Deleted topic from origin.".into(), false))
    );
}
