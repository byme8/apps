use std::path::PathBuf;

use gpui::TestAppContext;

use super::App;
use super::drive::StateDir;
use super::fixture::Repo;
use super::launch;
use crate::recent;

fn listed(app: &mut App) -> Vec<PathBuf> {
    app.read(|s, _| s.recent.iter().map(|r| r.path.clone()).collect())
}

fn is(a: &std::path::Path, repo: &Repo) -> bool {
    recent::same(a, repo.path())
}

fn open(app: &mut App, repo: &Repo) {
    let path = repo.path().to_path_buf();
    app.act(|s, _, cx| s.open_repo(path, cx));
    app.wait_idle();
}

fn two_repos(cx: &mut TestAppContext, test: &str) -> (Repo, Repo, StateDir, App) {
    let (a, b) = (
        Repo::new(&format!("{test}-a")),
        Repo::new(&format!("{test}-b")),
    );
    b.write("extra.txt", "x\n");
    b.commit("Only in b");
    let state = StateDir::new(test);
    let mut app = launch(cx, &a);
    app.with_state(&state);
    open(&mut app, &a);
    open(&mut app, &b);
    app.wait("both repositories to be recorded", |s| s.recent.len() == 2);
    (a, b, state, app)
}

#[gpui::test]
fn opening_two_repositories_records_them_most_recent_first(cx: &mut TestAppContext) {
    // TEST_POINT: the recent list drives the switcher and the start screen; order and persistence are what the user relies on.
    let (a, b, state, mut app) = two_repos(cx, "recent-order");
    let list = listed(&mut app);
    assert!(is(&list[0], &b) && is(&list[1], &a), "{list:?}");
    let file = std::fs::read_to_string(state.path().join(recent::FILE_NAME)).unwrap();
    let name = |r: &Repo| r.path().file_name().unwrap().to_string_lossy().into_owned();
    let at = |r: &Repo| file.find(&name(r)).unwrap_or_else(|| panic!("{file}"));
    assert!(at(&b) < at(&a), "{file}");
}

#[gpui::test]
fn the_switcher_opens_the_other_repository_and_resets_the_state(cx: &mut TestAppContext) {
    // TEST_POINT: switching repositories must not carry the previous scope, filters or log into the new one.
    let (a, b, _state, mut app) = two_repos(cx, "recent-switch");
    app.act(|s, _, cx| s.activate_branch("refs/heads/release", cx));
    app.wait("the scoped log", |s| {
        !s.log.loading && s.scope_key == "refs/heads/release"
    });
    app.act(|s, window, cx| s.open_repo_switch(window, cx));
    let choices = app.read(|s, cx| s.switch_choices(cx));
    assert_eq!(choices.len(), 1);
    assert!(is(&choices[0].path, &a));
    app.press("enter");
    app.wait("the other repository", |s| {
        s.repo.as_ref().is_some_and(|r| recent::same(r, a.path()))
            && !s.meta_loading
            && !s.log.loading
    });
    let (scope, filtered, switcher, rows) = app.read(|s, _| {
        (
            s.scope_key.clone(),
            s.log.filtered(),
            s.switcher.is_some(),
            s.log.len(),
        )
    });
    assert_eq!(scope, "all");
    assert!(!filtered && !switcher);
    assert_eq!(rows, a.count(&["--branches", "--tags", "HEAD"]));
    assert_ne!(rows, b.count(&["--branches", "--tags", "HEAD"]));
    assert_eq!(
        app.read(|s, _| s.repo_name()),
        a.path()
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
    );
}

#[gpui::test]
fn a_missing_recent_repository_is_flagged_and_refused(cx: &mut TestAppContext) {
    // TEST_POINT: a path that vanished must be reported, not opened as an empty repository.
    let (a, _b, _state, mut app) = two_repos(cx, "recent-missing");
    let gone = a.path().to_path_buf();
    drop(a);
    let missing = app.read(|s, _| {
        s.recent
            .iter()
            .filter(|r| !r.exists())
            .map(|r| r.path.clone())
            .collect::<Vec<_>>()
    });
    assert_eq!(missing, std::slice::from_ref(&gone));
    app.act(|s, window, cx| {
        s.open_repo_switch(window, cx);
        let r = s.recent.iter().find(|r| !r.exists()).cloned().unwrap();
        s.switch_to(r, window, cx);
    });
    let (text, error) = app.note().expect("a note");
    assert!(error && text.contains("no longer exists"), "{text}");
    assert!(app.read(|s, _| {
        s.repo
            .as_ref()
            .is_some_and(|r| r.as_path() != gone.as_path())
    }));

    app.act(|s, _, cx| s.close_repo(cx));
    let index = app.read(|s, _| s.recent.iter().position(|r| !r.exists()).unwrap());
    app.act(|s, _, cx| s.open_recent(index, cx));
    let error = app.read(|s, _| s.repo_error.clone().map(|e| e.to_string()));
    assert!(error.is_some_and(|e| e.contains("no longer exists. Remove it from the list")));
    assert!(app.read(|s, _| s.repo.is_none()));
}

#[gpui::test]
fn removing_a_recent_entry_drops_it_from_the_list_and_the_file(cx: &mut TestAppContext) {
    // TEST_POINT: the × button must persist the removal, otherwise the entry returns on the next start.
    let (a, b, state, mut app) = two_repos(cx, "recent-remove");
    let path = a.path().to_path_buf();
    app.act(|s, _, cx| s.forget(&path, cx));
    app.wait("the removal", |s| s.recent.len() == 1);
    let list = listed(&mut app);
    assert!(is(&list[0], &b));
    let file = std::fs::read_to_string(state.path().join(recent::FILE_NAME)).unwrap();
    assert!(
        !file.contains(&a.path().file_name().unwrap().to_string_lossy().into_owned()),
        "{file}"
    );
}

#[gpui::test]
fn the_start_screen_shows_when_no_repository_is_open_and_reopens_from_the_list(
    cx: &mut TestAppContext,
) {
    // TEST_POINT: closing the repository must land on the start screen, whose recent list opens a repository again.
    let (_a, b, _state, mut app) = two_repos(cx, "recent-start");
    app.act(|s, _, cx| s.close_repo(cx));
    assert!(app.read(|s, _| s.repo.is_none()
        && s.head.hash.is_none()
        && s.log.len() == 0
        && s.recent.len() == 2));
    app.act(|s, _, cx| s.open_recent(0, cx));
    app.wait("the repository", |s| {
        s.repo.is_some() && !s.meta_loading && !s.log.loading
    });
    assert!(app.read(|s, _| s.repo.as_ref().is_some_and(|r| recent::same(r, b.path()))));
}
