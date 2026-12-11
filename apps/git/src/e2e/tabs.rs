use std::time::{Duration, Instant};

use gpui::TestAppContext;

use super::changes::{active_pane, dirty, key, to_changes};
use super::drive::StateDir;
use super::fixture::Repo;
use super::{App, launch};
use crate::tabs_state;
use crate::ui::changes::{Group, LeftMode};
use crate::ui::tabs::TabKey;

fn diff(group: Group, path: &str) -> TabKey {
    TabKey::Diff(key(group, path))
}

fn keys(app: &mut App) -> Vec<TabKey> {
    app.read(|s, _| s.changes.tabs.list.iter().map(|t| t.key.clone()).collect())
}

fn flags(app: &mut App) -> Vec<(bool, bool)> {
    app.read(|s, _| {
        s.changes
            .tabs
            .list
            .iter()
            .map(|t| (t.preview, t.pinned))
            .collect()
    })
}

fn active(app: &mut App) -> Option<TabKey> {
    app.read(|s, _| s.changes.tabs.active_key())
}

fn select(app: &mut App, group: Group, path: &str) {
    app.act(|s, _, cx| s.select_change(key(group, path), cx));
}

fn keep(app: &mut App, tab: TabKey) {
    app.act(|s, _, cx| s.keep_tab(&tab, cx));
}

fn changes_without_tabs(name: &str, cx: &mut TestAppContext) -> (Repo, App) {
    let repo = dirty(name);
    let mut app = launch(cx, &repo);
    to_changes(&mut app);
    app.act(|s, _, cx| {
        let all = s.changes.tabs.all();
        s.changes.tabs.remove(&all);
        cx.notify();
    });
    (repo, app)
}

#[gpui::test]
fn single_clicks_share_one_preview_tab_and_a_double_click_keeps_it(cx: &mut TestAppContext) {
    // TEST_POINT: a single click previews in one reusable tab; a double click keeps it so the next click opens a new preview.
    let (_repo, mut app) = changes_without_tabs("tabs-preview", cx);
    select(&mut app, Group::Changes, "config.json");
    select(&mut app, Group::Untracked, "new_file.txt");
    assert_eq!(keys(&mut app), [diff(Group::Untracked, "new_file.txt")]);
    assert_eq!(flags(&mut app), [(true, false)]);
    keep(&mut app, diff(Group::Untracked, "new_file.txt"));
    select(&mut app, Group::Changes, "config.json");
    assert_eq!(
        keys(&mut app),
        [
            diff(Group::Untracked, "new_file.txt"),
            diff(Group::Changes, "config.json")
        ]
    );
    assert_eq!(flags(&mut app), [(false, false), (true, false)]);
    assert_eq!(active(&mut app), Some(diff(Group::Changes, "config.json")));
}

#[gpui::test]
fn a_diff_tab_stays_open_beside_file_tabs_and_shows_its_pane(cx: &mut TestAppContext) {
    // TEST_POINT: tabs are shared across Changes and Files; switching mode must not drop a diff tab, and activating it shows its diff.
    let (_repo, mut app) = changes_without_tabs("tabs-modes", cx);
    select(&mut app, Group::Changes, "config.json");
    keep(&mut app, diff(Group::Changes, "config.json"));
    app.act(|s, window, cx| s.set_left_mode(LeftMode::Files, window, cx));
    app.wait("the file tree", |s| s.files.row_of("README.md").is_some());
    app.act(|s, _, cx| s.select_file_row("README.md".into(), cx));
    assert_eq!(
        keys(&mut app),
        [
            diff(Group::Changes, "config.json"),
            TabKey::File("README.md".into())
        ]
    );
    app.act(|s, _, cx| s.activate_tab(0, cx));
    app.settle();
    assert_eq!(active(&mut app), Some(diff(Group::Changes, "config.json")));
    app.wait("the diff pane", |s| active_pane(s).is_some());
    let title = loop {
        app.settle();
        let ready = app.read(|s, cx| active_pane(s).filter(|p| p.read(cx).probe_ready()));
        if let Some(pane) = ready {
            break app.read(|_, cx| pane.read(cx).probe_title());
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(title.as_deref(), Some("config.json"));
}

#[gpui::test]
fn close_others_keeps_pinned_tabs_and_the_clicked_one(cx: &mut TestAppContext) {
    // TEST_POINT: Close Others must never close a pinned tab, only the unpinned ones besides the clicked tab.
    let (_repo, mut app) = changes_without_tabs("tabs-close-others", cx);
    for (group, path) in [
        (Group::Staged, "greeting.txt"),
        (Group::Changes, "config.json"),
        (Group::Untracked, "new_file.txt"),
    ] {
        select(&mut app, group, path);
        keep(&mut app, diff(group, path));
    }
    app.act(|s, _, cx| s.pin_tab(2, true, cx));
    assert_eq!(app.read(|s, _| s.changes.tabs.pinned_count()), 1);
    let clicked = diff(Group::Staged, "greeting.txt");
    app.act(|s, window, cx| {
        let at = s.changes.tabs.find(&clicked).unwrap();
        let others = s.changes.tabs.others(at);
        s.close_tabs(others, window, cx);
    });
    assert_eq!(
        keys(&mut app),
        [diff(Group::Untracked, "new_file.txt"), clicked]
    );
    assert_eq!(flags(&mut app), [(false, true), (false, false)]);
}

fn saved(dir: &StateDir, repo: &std::path::Path) -> tabs_state::SavedTabs {
    tabs_state::load(dir.path(), repo).unwrap().value
}

#[gpui::test]
fn tabs_mode_pin_and_active_come_back_when_the_repository_reopens(cx: &mut TestAppContext) {
    // TEST_POINT: reopening a repository with the same state directory restores its mode, tabs, pin and active tab.
    let repo = dirty("tabs-restore");
    let state = StateDir::new("tabs-restore");
    let mut app = launch(cx, &repo);
    app.with_state(&state);
    let root = app.read(|s, _| s.repo.clone().unwrap());
    to_changes(&mut app);
    app.act(|s, _, cx| {
        let all = s.changes.tabs.all();
        s.changes.tabs.remove(&all);
        s.persist_tabs(cx);
    });
    for (group, path) in [
        (Group::Staged, "greeting.txt"),
        (Group::Changes, "config.json"),
    ] {
        select(&mut app, group, path);
        keep(&mut app, diff(group, path));
    }
    app.act(|s, _, cx| s.pin_tab(1, true, cx));
    app.act(|s, _, cx| s.activate_tab(0, cx));
    let want = keys(&mut app);
    let start = Instant::now();
    while saved(&state, &root).tabs.len() != 2 || saved(&state, &root).active != Some(0) {
        app.settle();
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "the tabs were never saved"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    drop(app);

    let mut again = launch(cx, &repo);
    again.with_state(&state);
    again.act(|s, _, cx| s.open_repo(root.clone(), cx));
    again.wait("the tabs to be restored", |s| {
        s.changes.tabs.restored && !s.changes.tabs.list.is_empty()
    });
    assert!(again.read(|s, _| s.changes.mode == LeftMode::Changes));
    let got = keys(&mut again);
    assert_eq!(got.len(), want.len());
    assert!(want.iter().all(|k| got.contains(k)));
    assert_eq!(flags(&mut again).iter().filter(|f| f.1).count(), 1);
    assert_eq!(active(&mut again), Some(want[0].clone()));
}

#[gpui::test]
fn closing_the_last_tab_in_changes_stays_closed_after_a_refresh(cx: &mut TestAppContext) {
    // TEST_POINT: a refresh must not reopen the first change after the user closed every tab.
    let (_repo, mut app) = changes_without_tabs("tabs-stay-closed", cx);
    select(&mut app, Group::Changes, "config.json");
    app.act(|s, window, cx| s.close_tab_at(0, window, cx));
    assert!(keys(&mut app).is_empty());
    app.act(|s, _, cx| s.refresh(cx));
    app.wait_idle();
    app.settle();
    assert!(keys(&mut app).is_empty());
}
