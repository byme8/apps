use std::path::Path;

use gpui::TestAppContext;

use super::changes::{dirty, key, to_changes};
use super::drive::StateDir;
use super::fixture::Repo;
use super::{App, launch};
use crate::open_windows::{Wants, listen, shown_elsewhere};
use crate::ui::changes::{Group, LeftMode};
use crate::ui::dialogs::Dialog;

fn follow(app: &mut App, state: &StateDir, started_with: &Path) {
    let listening = listen(state.path()).unwrap();
    let started_with = Some(started_with.to_path_buf());
    app.act(|s, window, cx| s.follow_second_starts(listening, started_with, window, cx));
}

fn second_start(app: &mut App, state: &StateDir, root: &Path, select: Option<&str>) -> bool {
    let wants = Wants {
        root: root.to_path_buf(),
        shows_changes: select.is_some(),
        select: select.map(str::to_string),
    };
    let dir = state.path().to_path_buf();
    let start = std::thread::spawn(move || shown_elsewhere(&dir, &wants));
    app.wait("the window's answer", |_| start.is_finished());
    start.join().unwrap()
}

#[gpui::test]
fn a_second_start_shows_the_changes_and_selects_the_file(cx: &mut TestAppContext) {
    // TEST_POINT: the open window has to show what a new window would have shown.
    let repo = dirty("second-changes");
    let state = StateDir::new("second-changes");
    let mut app = launch(cx, &repo);
    follow(&mut app, &state, repo.path());
    repo.write("late.txt", "written after the window loaded\n");
    assert!(second_start(
        &mut app,
        &state,
        repo.path(),
        Some("late.txt")
    ));
    let selected = Some(key(Group::Untracked, "late.txt"));
    app.wait("the file to be selected", |s| s.changes.sel == selected);
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Changes));
}

#[gpui::test]
fn a_second_start_leaves_an_open_dialog_as_it_is(cx: &mut TestAppContext) {
    // TEST_POINT: switching the view under a confirmation could change what it confirms.
    let repo = dirty("second-dialog");
    let state = StateDir::new("second-dialog");
    let mut app = launch(cx, &repo);
    follow(&mut app, &state, repo.path());
    to_changes(&mut app);
    app.act(|s, window, cx| s.discard_change(&key(Group::Changes, "config.json"), window, cx));
    app.act(|s, window, cx| s.set_left_mode(LeftMode::Branches, window, cx));
    let selected = app.read(|s, _| s.changes.sel.clone());
    assert!(second_start(
        &mut app,
        &state,
        repo.path(),
        Some("new_file.txt")
    ));
    app.wait_idle();
    assert!(app.read(|s, _| matches!(&s.ops.dialog, Some(Dialog::Confirm { .. }))));
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Branches));
    assert!(app.read(|s, _| s.changes.sel == selected && s.launch.mode.is_none()));
}

#[gpui::test]
fn a_second_start_for_another_repository_is_answered_no(cx: &mut TestAppContext) {
    // TEST_POINT: that start has to open its own window.
    let repo = dirty("second-own");
    let other = Repo::new("second-other");
    let state = StateDir::new("second-own");
    let mut app = launch(cx, &repo);
    follow(&mut app, &state, repo.path());
    assert!(!second_start(
        &mut app,
        &state,
        other.path(),
        Some("greeting.txt")
    ));
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Branches && s.launch.mode.is_none()));
}

#[gpui::test]
fn while_the_repository_opens_the_started_folder_is_answered_yes(cx: &mut TestAppContext) {
    // TEST_POINT: a second start during a slow first load must not open a second window.
    let repo = dirty("second-opening");
    let other = Repo::new("second-opening-other");
    let state = StateDir::new("second-opening");
    let mut app = launch(cx, &repo);
    follow(&mut app, &state, repo.path());
    app.act(|s, _, cx| {
        s.close_repo(cx);
        s.opening = true;
    });
    assert!(second_start(&mut app, &state, repo.path(), None));
    assert!(!second_start(&mut app, &state, other.path(), None));
}
