use gpui::TestAppContext;

use super::fixture::Repo;
use super::launch;
use crate::git::workspace::{self, Kind};

fn labels(app: &mut super::App) -> Vec<String> {
    app.read(|s, _| {
        let ws = s.workspace.as_ref().unwrap();
        (0..ws.rows.len())
            .filter_map(|i| ws.row(i).map(|r| r.label.clone()))
            .collect()
    })
}

fn path_of(app: &mut super::App, kind: Kind) -> std::path::PathBuf {
    app.read(|s, _| {
        let ws = s.workspace.as_ref().unwrap();
        ws.repos
            .iter()
            .find(|r| r.kind == kind)
            .unwrap()
            .path
            .clone()
    })
}

#[gpui::test]
fn worktrees_sit_under_an_open_node_and_open_like_repositories(cx: &mut TestAppContext) {
    let folder = Repo::empty("wt-folder");
    folder.git(&["init", "-q", "-b", "main", "repo"]);
    folder.git(&["-C", "repo", "commit", "-q", "--allow-empty", "-m", "base"]);
    folder.git(&[
        "-C", "repo", "worktree", "add", "-q", "-b", "side", "../side",
    ]);
    let host = Repo::new("wt-host");
    let mut app = launch(cx, &host);
    let root = folder.path().to_path_buf();
    app.act(|s, _, cx| {
        let repos = workspace::scan(&root);
        s.set_workspace(root, repos, None, cx);
    });
    assert_eq!(labels(&mut app), vec!["repo", ".worktrees", "side"]);

    let group = path_of(&mut app, Kind::Worktrees);
    app.act(|s, window, cx| s.enter_repo(group.clone(), None, None, window, cx));
    assert_eq!(labels(&mut app), vec!["repo", ".worktrees"]);
    app.act(|s, window, cx| s.enter_repo(group, None, None, window, cx));
    assert_eq!(labels(&mut app), vec!["repo", ".worktrees", "side"]);
    assert!(app.read(|s, _| s.repo.is_none()));

    let side = path_of(&mut app, Kind::Worktree);
    app.act(|s, window, cx| s.enter_repo(side.clone(), None, None, window, cx));
    app.wait("the worktree to load", |s| {
        s.repo.as_ref() == Some(&side) && !s.meta_loading && s.head.hash.is_some()
    });
    assert_eq!(
        app.read(|s, _| s.head.branch.clone()).as_deref(),
        Some("side")
    );
}

fn open_without_scan(app: &mut super::App, path: std::path::PathBuf) {
    app.act(|s, _, cx| s.open_path(path, false, cx));
    app.wait("the repository to load", |s| {
        s.workspace.is_some() && s.repo.is_some() && !s.meta_loading && s.head.hash.is_some()
    });
}

#[gpui::test]
fn one_repository_with_worktrees_opens_with_its_worktrees_listed(cx: &mut TestAppContext) {
    // TEST_POINT: a repository opened without a folder scan (start-up, recent list) must still list its worktrees, and so must one of its worktrees.
    let folder = Repo::empty("wt-single");
    folder.git(&["init", "-q", "-b", "main", "repo"]);
    folder.git(&["-C", "repo", "commit", "-q", "--allow-empty", "-m", "base"]);
    folder.git(&[
        "-C", "repo", "worktree", "add", "-q", "-b", "side", "../side",
    ]);
    let host = Repo::new("wt-single-host");
    let mut app = launch(cx, &host);
    let active = |app: &mut super::App, name: &str| {
        app.read(|s, _| s.repo.as_ref().unwrap().ends_with(name))
    };

    open_without_scan(&mut app, folder.path().join("repo"));
    assert_eq!(labels(&mut app), vec!["repo", ".worktrees", "side"]);
    assert!(active(&mut app, "repo"));

    open_without_scan(&mut app, folder.path().join("side"));
    assert_eq!(labels(&mut app), vec!["repo", ".worktrees", "side"]);
    assert!(active(&mut app, "side"));
}
