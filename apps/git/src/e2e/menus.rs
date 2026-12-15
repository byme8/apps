use gpui::{TestAppContext, point, px};

use super::fixture::Repo;
use super::launch;
use crate::ui::dialogs::Dialog;
use crate::ui::ops_ui::OpAction;

fn open_log_menu(app: &mut super::App, subject: &str) -> String {
    let (index, hash) = app.read(|s, _| {
        let i = s
            .log
            .commits
            .iter()
            .position(|c| c.subject == subject)
            .unwrap();
        (i, s.log.commits[i].hash.clone())
    });
    app.act(|s, window, cx| s.open_log_menu(index, point(px(0.0), px(40.0)), window, cx));
    assert!(app.menu_open());
    hash
}

#[gpui::test]
fn log_menu_cherry_picks_a_commit_onto_the_current_branch(cx: &mut TestAppContext) {
    // TEST_POINT: the first log-menu entry asks for confirmation, then applies the commit as a new HEAD commit.
    let repo = Repo::new("pick-clean");
    let mut app = launch(cx, &repo);
    let hash = open_log_menu(&mut app, "Add new feature and drop old file");
    app.menu_pick(1);
    assert!(app.read(|s, _| matches!(&s.ops.dialog, Some(Dialog::Confirm { confirm, .. }) if confirm == "Cherry-pick")));
    assert_eq!(repo.subjects(&["-1"]), ["Work after the release"]);
    app.confirm();
    assert_eq!(
        repo.subjects(&["-1"]),
        ["Add new feature and drop old file"]
    );
    assert!(std::path::Path::new(&repo.path().join("docs/new_feature.txt")).exists());
    let short = &hash[..8];
    assert_eq!(
        app.note(),
        Some((format!("Cherry-picked {short} onto main."), false))
    );
    assert!(app.read(|s, _| s.ops.dialog.is_none()));
}

#[gpui::test]
fn a_conflicted_cherry_pick_shows_the_dialog_and_can_be_aborted(cx: &mut TestAppContext) {
    // TEST_POINT: a conflicting pick leaves a pick in progress; the dialog lists the files and Abort restores the branch.
    let repo = Repo::new("pick-conflict");
    let head = repo.git(&["rev-parse", "HEAD"]);
    let mut app = launch(cx, &repo);
    open_log_menu(&mut app, "Greet from the feature");
    app.menu_pick(1);
    app.confirm();
    let paths = app.read(|s, _| match &s.ops.dialog {
        Some(Dialog::Conflict(p)) => Some(p.clone()),
        _ => None,
    });
    assert_eq!(
        paths,
        Some(vec!["config.json".to_string(), "greeting.txt".to_string()])
    );
    let (text, error) = app.note().unwrap();
    assert!(error && text.contains("conflicts in 2 files"), "{text}");
    assert!(
        !repo
            .git_any(&["rev-parse", "-q", "--verify", "CHERRY_PICK_HEAD"])
            .is_empty()
    );
    assert_eq!(app.read(|s, _| s.work.conflicted), 2);

    app.act(|s, _, cx| {
        s.ops.dialog = None;
        s.run_op(OpAction::CherryPickAbort, cx);
    });
    app.wait_idle();
    assert!(
        repo.git_any(&["rev-parse", "-q", "--verify", "CHERRY_PICK_HEAD"])
            .is_empty()
    );
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert_eq!(app.note(), Some(("Cherry-pick aborted.".into(), false)));
}

#[gpui::test]
fn log_menu_checks_out_a_commit_detached(cx: &mut TestAppContext) {
    // TEST_POINT: the detached checkout must leave no branch checked out and the title must say where HEAD is.
    let repo = Repo::new("detach");
    let mut app = launch(cx, &repo);
    let hash = open_log_menu(&mut app, "Greet from main");
    app.menu_pick(2);
    app.confirm();
    assert_eq!(repo.git_any(&["symbolic-ref", "-q", "HEAD"]), "");
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), hash);
    let label = app.read(|s, _| s.head_label());
    assert_eq!(label, format!("Detached at {}", &hash[..8]));
    assert!(app.read(|s, _| s.head.branch.is_none()));
}
