use gpui::TestAppContext;

use super::fixture::Repo;
use super::launch;
use crate::git::batch::{BatchKind, RepoResult};
use crate::git::ops::PullMode;
use crate::git::workspace;
use crate::ui::changes::LeftMode;

fn folder_of_two(name: &str) -> Repo {
    let folder = Repo::empty(name);
    for repo in ["alpha", "beta"] {
        folder.git(&["init", "-q", "-b", "main", repo]);
        folder.git(&["-C", repo, "commit", "-q", "--allow-empty", "-m", "base"]);
    }
    std::fs::write(folder.path().join("alpha").join("notes.txt"), "draft\n").unwrap();
    folder
}

#[gpui::test]
fn a_folder_drills_into_a_repository_and_back_keeping_each_tab(cx: &mut TestAppContext) {
    // TEST_POINT: entering a repository from the folder overview brings back the tab it last showed, and Alt+Up returns to the overview.
    let folder = folder_of_two("folder-drill");
    let host = Repo::new("folder-drill-host");
    let mut app = launch(cx, &host);
    let root = folder.path().to_path_buf();
    app.act(|s, _, cx| {
        let repos = workspace::scan(&root);
        s.set_workspace(root.clone(), repos, None, cx);
    });
    assert!(app.read(|s, _| s.at_folder() && s.changes.mode == LeftMode::Repos));
    app.wait("the folder status", |s| {
        s.workspace.as_ref().is_some_and(|w| w.status.len() == 2)
    });
    let files = app.read(|s, _| {
        let ws = s.workspace.as_ref().unwrap();
        let alpha = ws.repos.iter().find(|r| r.label == "alpha").unwrap();
        ws.status[&alpha.path].files.clone()
    });
    assert_eq!(files.len(), 1);
    assert_eq!(
        (files[0].letter, files[0].path.as_str()),
        ('U', "notes.txt")
    );

    let alpha = root.join("alpha");
    let beta = root.join("beta");
    app.act(|s, window, cx| {
        s.enter_repo(
            alpha.clone(),
            Some(LeftMode::Changes),
            Some("notes.txt".into()),
            window,
            cx,
        )
    });
    app.wait("alpha's changes", |s| {
        s.changes.loaded && s.repo.as_ref() == Some(&alpha)
    });
    assert!(app.read(|s, _| !s.at_folder() && s.changes.mode == LeftMode::Changes));
    assert_eq!(
        app.read(|s, _| s.changes.sel.as_ref().map(|k| k.path.clone())),
        Some("notes.txt".into())
    );

    app.act(|s, window, cx| s.back_to_folder(window, cx));
    assert!(app.read(|s, _| s.at_folder()));

    app.act(|s, window, cx| s.enter_repo(beta.clone(), None, None, window, cx));
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Branches));
    app.act(|s, window, cx| s.back_to_folder(window, cx));
    app.act(|s, window, cx| s.enter_repo(alpha.clone(), None, None, window, cx));
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Changes));
}

#[gpui::test]
fn batch_runs_report_each_repository_and_never_stop_on_one(cx: &mut TestAppContext) {
    // TEST_POINT: Fetch all and Pull all run on every repository; one without an upstream is skipped, not failed, and the rest still finish.
    let folder = folder_of_two("folder-batch");
    let host = Repo::new("folder-batch-host");
    let mut app = launch(cx, &host);
    let root = folder.path().to_path_buf();
    app.act(|s, _, cx| {
        let repos = workspace::scan(&root);
        s.set_workspace(root.clone(), repos, None, cx);
    });
    app.wait("the folder status", |s| {
        s.workspace.as_ref().is_some_and(|w| w.status.len() == 2)
    });
    app.act(|s, _, cx| s.run_batch(BatchKind::Fetch, None, cx));
    app.wait("the fetch to finish", |s| !s.busy());
    let fetched = app.read(|s, _| s.workspace.as_ref().unwrap().folder.results.clone());
    assert_eq!(fetched.len(), 2);
    assert!(fetched.values().all(|r| matches!(r, RepoResult::Done(_))));
    assert_eq!(app.note(), Some(("Fetched 2.".into(), false)));

    app.act(|s, _, cx| s.run_batch(BatchKind::Pull(PullMode::FastForward), None, cx));
    app.wait("the pull to finish", |s| !s.busy());
    let pulled = app.read(|s, _| s.workspace.as_ref().unwrap().folder.results.clone());
    assert!(
        pulled
            .values()
            .all(|r| r == &RepoResult::Skipped("no upstream".into()))
    );
    assert_eq!(app.note(), Some(("Pulled 0 · 2 skipped.".into(), false)));
}
