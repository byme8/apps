use gpui::TestAppContext;

use super::fixture::Repo;
use super::{App, launch};
use crate::git::workspace::{self, FoundRepo};
use crate::ui::changes::LeftMode;

fn folder(test: &str) -> (Repo, Vec<FoundRepo>) {
    let dir = Repo::empty(test);
    dir.git(&["init", "-q", "-b", "main", "repo"]);
    dir.git(&["-C", "repo", "commit", "-q", "--allow-empty", "-m", "base"]);
    dir.git(&[
        "-C", "repo", "worktree", "add", "-q", "-b", "side", "../side",
    ]);
    let repos = workspace::scan(dir.path());
    (dir, repos)
}

fn enter(app: &mut App, repo: &FoundRepo) {
    let path = repo.path.clone();
    app.act(|s, window, cx| s.enter_repo(path, None, None, window, cx));
    app.wait("the repository to load", |s| {
        s.repo.as_ref() == Some(&repo.path) && !s.meta_loading && s.head.hash.is_some()
    });
}

fn shown(app: &mut App) -> bool {
    app.read(|s, _| s.repos_shown())
}

#[gpui::test]
fn repositories_are_listed_only_when_there_is_a_choice(cx: &mut TestAppContext) {
    // TEST_POINT: without the list nothing else in the column leads to a worktree, or away from one that was removed.
    let (dir, repos) = folder("sidebar-choice");
    let host = Repo::new("sidebar-host");
    let mut app = launch(cx, &host);
    assert!(!shown(&mut app));

    let (root, all) = (dir.path().to_path_buf(), repos.clone());
    app.act(|s, _, cx| s.set_workspace(root, all, None, cx));
    let side = repos.iter().find(|r| r.path.ends_with("side")).unwrap();
    enter(&mut app, side);
    let group = repos.iter().find(|r| !r.opens()).unwrap().path.clone();
    app.act(|s, _, cx| s.toggle_workspace_repo(&group, cx));
    assert!(shown(&mut app), "collapsed worktrees still count");

    let left = vec![repos[0].clone()];
    app.act(|s, _, _| s.workspace.as_mut().unwrap().replace_repos(left));
    assert!(shown(&mut app), "the open worktree was removed");
    enter(&mut app, &repos[0]);
    assert!(!shown(&mut app), "one repository is left, and it is open");
    app.act(|s, window, cx| s.back_to_folder(window, cx));
    assert!(!app.read(|s, _| s.at_folder()));
}

#[gpui::test]
fn opening_a_lone_repository_leaves_the_overview(cx: &mut TestAppContext) {
    // TEST_POINT: the overview's keys drive the repository list, which a lone repository does not have.
    let (dir, repos) = folder("sidebar-overview");
    let host = Repo::new("sidebar-lone");
    let mut app = launch(cx, &host);
    let root = dir.path().to_path_buf();
    app.act(|s, _, cx| s.set_workspace(root, repos, None, cx));
    assert!(app.read(|s, _| s.at_folder()));
    let lone = host.path().to_path_buf();
    app.act(|s, _, cx| s.open_path(lone, false, cx));
    app.wait("the lone repository", |s| {
        s.workspace.is_none() && s.repo.is_some() && !s.meta_loading
    });
    assert!(app.read(|s, _| s.changes.mode != LeftMode::Repos));
    assert!(!shown(&mut app));
}
