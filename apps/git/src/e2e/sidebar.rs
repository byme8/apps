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

fn click(app: &mut App, id: &'static str) {
    app.settle();
    let bounds = app
        .cx
        .debug_bounds(id)
        .unwrap_or_else(|| panic!("missing {id}"));
    app.cx
        .simulate_click(bounds.center(), gpui::Modifiers::none());
    app.settle();
}

#[gpui::test]
fn breadcrumbs_replace_the_list_and_preserve_the_work_tab(cx: &mut TestAppContext) {
    // TEST_POINT: browsing ancestors keeps the checked-out branch and the working tab available.
    let (dir, repos) = folder("crumbs");
    let host = Repo::new("crumbs-host");
    let mut app = launch(cx, &host);
    let root = dir.path().to_path_buf();
    app.act(|s, _, cx| s.set_workspace(root, repos.clone(), None, cx));
    enter(
        &mut app,
        repos.iter().find(|r| r.path.ends_with("side")).unwrap(),
    );
    app.act(|s, w, cx| s.set_left_mode(LeftMode::Files, w, cx));
    click(&mut app, "crumb-repo");
    assert!(app.read(|s, _| s.at_folder()));
    click(&mut app, "crumb-folder");
    assert!(app.read(|s, _| s.chrome.sidebar.folders));
    app.press("escape");
    assert!(app.read(|s, _| s.at_folder() && !s.chrome.sidebar.folders));
    click(&mut app, "crumb-work");
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Files));
    click(&mut app, "nav-back");
    assert!(app.read(|s, _| s.at_folder()));
    click(&mut app, "nav-forward");
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Files));
    click(&mut app, "crumb-branch");
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Branches));
    app.act(|s, _, _| s.branch_sel.set_focus("refs/heads/side".into()));
    app.press("enter");
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Files));
}

#[gpui::test]
fn inspecting_another_branch_does_not_check_it_out(cx: &mut TestAppContext) {
    // TEST_POINT: entering a different ref goes to its log, never the working tree.
    let repo = Repo::new("crumb-inspect");
    let mut app = launch(cx, &repo);
    click(&mut app, "crumb-branch");
    app.act(|s, _, _| s.branch_sel.set_focus("refs/heads/release".into()));
    app.press("enter");
    assert!(app.read(|s, _| {
        s.scope_key == "refs/heads/release" && s.changes.mode == LeftMode::Branches
    }));
    assert_eq!(repo.git(&["branch", "--show-current"]), "main");
}

#[gpui::test]
fn a_folder_with_one_repository_skips_the_repository_list(cx: &mut TestAppContext) {
    // TEST_POINT: opening a container with one child must reach the branch tree directly.
    let dir = Repo::empty("one-child");
    dir.git(&["init", "-q", "-b", "main", "only"]);
    let host = Repo::new("one-child-host");
    let mut app = launch(cx, &host);
    click(&mut app, "crumb-folder");
    app.act(|s, _, cx| s.open_path(dir.path().to_owned(), true, cx));
    app.wait("the child repository", |s| {
        s.repo.as_ref().is_some_and(|path| path.ends_with("only")) && !s.meta_loading
    });
    assert!(app.read(|s, _| !s.chrome.sidebar.folders && s.changes.mode == LeftMode::Branches));
    assert!(app.cx.debug_bounds("crumb-repo").is_none());
}
