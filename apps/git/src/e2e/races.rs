use gpui::TestAppContext;

use super::fixture::Repo;
use super::launch;
use crate::ui::cleanup::Cleanup;
use crate::ui::dialogs::Dialog;
use crate::ui::ops_ui::OpAction;

#[gpui::test]
fn stale_propagate_plan_is_not_applied_to_a_newer_dialog(cx: &mut TestAppContext) {
    // TEST_POINT: a plan used to fill whichever Propagate dialog was open, so "Merge" could run
    // the pairs of a dialog the user had already replaced.
    let repo = Repo::new("stale-plan");
    let mut app = launch(cx, &repo);
    app.act(|s, window, cx| {
        s.open_manual_merge("feature/greetings".into(), "main".into(), window, cx);
        s.open_manual_merge("release".into(), "main".into(), window, cx);
    });
    app.wait("the plan to load", |s| {
        s.propagate().is_some_and(|p| p.plan.is_some())
    });
    app.settle();
    let (title, pairs) = app.read(|s, _| {
        let p = s.propagate().unwrap();
        (p.title.clone(), p.pairs())
    });
    assert_eq!(title, "Merge release into main");
    assert_eq!(pairs, vec![("release".to_string(), "main".to_string())]);
}

#[gpui::test]
fn open_repo_is_refused_while_an_operation_runs(cx: &mut TestAppContext) {
    // TEST_POINT: opening a repository mid-operation reset the state the operation reports into.
    let repo = Repo::new("busy-open");
    let other = Repo::new("busy-other");
    let mut app = launch(cx, &repo);
    let before = app.read(|s, _| s.repo.clone());
    let target = other.path().to_path_buf();
    app.act(|s, _, cx| {
        s.ops.running = Some("Fetching...".into());
        s.open_repo(target, cx);
    });
    let (after, note) = app.read(|s, _| (s.repo.clone(), s.ops.note.clone()));
    assert_eq!(after, before);
    assert!(note.is_some_and(|(text, error)| error && text.contains("running operation")));
}

#[gpui::test]
fn an_outcome_for_another_repository_is_dropped(cx: &mut TestAppContext) {
    // TEST_POINT: "Delete anyway" used to be offered for an old repository's branch in a new one.
    let repo = Repo::new("op-repo");
    let other = Repo::new("op-other");
    let mut app = launch(cx, &repo);
    let target = other.path().to_path_buf();
    app.act(|s, _, cx| {
        s.run_op(
            OpAction::DeleteLocal {
                name: "feature/greetings".into(),
                force: false,
            },
            cx,
        );
        s.repo = Some(target);
    });
    app.wait("the operation to finish", |s| !s.busy());
    assert!(app.read(|s, _| s.ops.dialog.is_none() && s.ops.note.is_none()));
}

#[gpui::test]
fn an_older_cleanup_load_does_not_overwrite_a_newer_one(cx: &mut TestAppContext) {
    // TEST_POINT: cleanup loads finish in any order; only the latest may fill the list.
    let repo = Repo::new("cleanup-gen");
    let mut app = launch(cx, &repo);
    let newer = vec![("newer".to_string(), true)];
    let shown = newer.clone();
    app.act(|s, window, cx| {
        s.open_cleanup(window, cx);
        s.ops.dialog = Some(Dialog::Cleanup(Cleanup {
            list: Some(Ok(shown)),
            generation: 0,
        }));
    });
    app.settle();
    let list = app.read(|s, _| s.cleanup().and_then(|c| c.list.clone()));
    assert_eq!(list, Some(Ok(newer)));
}
