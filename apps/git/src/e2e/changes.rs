use std::time::Duration;

use gpui::{TestAppContext, px};

use super::App;
use super::fixture::Repo;
use super::launch;
use crate::ui::changes::{ChangeRow, Group, LeftMode, RowKey};
use crate::ui::dialogs::Dialog;

pub fn dirty(test: &str) -> Repo {
    let repo = Repo::new(test);
    repo.write("greeting.txt", "staged edit\n");
    repo.git(&["add", "greeting.txt"]);
    repo.write("config.json", "{\"mode\": \"unstaged\"}\n");
    repo.write("new_file.txt", "brand new\n");
    repo
}

pub fn to_changes(app: &mut App) {
    app.act(|s, window, cx| s.set_left_mode(LeftMode::Changes, window, cx));
    app.settle();
}

pub fn key(group: Group, path: &str) -> RowKey {
    RowKey {
        group,
        path: path.into(),
    }
}

fn rows(app: &mut App) -> Vec<String> {
    app.read(|s, _| {
        s.changes
            .rows
            .iter()
            .map(|r| match r {
                ChangeRow::Header(g, n) => format!("{}:{n}", g.title()),
                ChangeRow::Folder { key, .. } => format!("  {key}"),
                ChangeRow::File(_, e, _) => format!("  {}", e.path),
            })
            .collect()
    })
}

fn index(repo: &Repo) -> Vec<String> {
    repo.git_any(&["diff", "--cached", "--name-only"])
        .lines()
        .map(str::to_string)
        .collect()
}

pub fn active_pane(
    s: &crate::ui::shell::Shell,
) -> Option<gpui::Entity<crate::ui::compare::FileDiffPane>> {
    s.changes.tabs.active_tab().and_then(|t| t.pane.clone())
}

fn diff_of(app: &mut App) -> (Option<String>, Option<String>) {
    for _ in 0..400 {
        app.settle();
        let ready = app.read(|s, cx| active_pane(s).is_some_and(|d| d.read(cx).probe_ready()));
        if ready {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    app.read(|s, cx| {
        let pane = active_pane(s).unwrap();
        let d = pane.read(cx);
        assert!(d.probe_ready(), "the diff did not load");
        (d.probe_title(), d.probe_caption())
    })
}

#[gpui::test]
fn the_changes_mode_lists_groups_with_counts(cx: &mut TestAppContext) {
    // TEST_POINT: the left-pane mode switch must show each group with its count, in the fixed group order.
    let repo = dirty("changes-groups");
    let mut app = launch(cx, &repo);
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Branches));
    to_changes(&mut app);
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Changes));
    assert_eq!(
        rows(&mut app),
        [
            "Staged changes:1",
            "  greeting.txt",
            "Changes:1",
            "  config.json",
            "Untracked:1",
            "  new_file.txt"
        ]
    );
    app.act(|s, _, cx| s.toggle_group(Group::Changes, cx));
    assert_eq!(rows(&mut app)[2], "Changes:1");
    assert_eq!(rows(&mut app).len(), 5);
    app.act(|s, window, cx| s.set_left_mode(LeftMode::Branches, window, cx));
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Branches));
}

#[gpui::test]
fn a_mode_switch_keeps_the_new_pane_visible_while_it_fades_in(cx: &mut TestAppContext) {
    // TEST_POINT: the 200 ms content fade starts at 40%, so the new pane is laid out and never blank mid-fade.
    let repo = dirty("changes-fade");
    let mut app = launch(cx, &repo);
    app.act(|s, window, cx| s.set_left_mode(LeftMode::Files, window, cx));
    assert!(app.cx.debug_bounds("changes-list").is_none());
    app.act(|s, window, cx| s.set_left_mode(LeftMode::Changes, window, cx));
    let stages = [
        "fade-left-changes-4",
        "fade-left-changes-5",
        "fade-left-changes-6",
        "fade-left-changes-7",
        "fade-left-changes-8",
        "fade-left-changes-9",
        "fade-left-changes-10",
    ];
    let stage = |app: &mut App| stages.iter().position(|s| app.cx.debug_bounds(s).is_some());
    assert_eq!(stage(&mut app), Some(0), "the fade starts at 40%");
    for _ in 0..6 {
        let list = app
            .cx
            .debug_bounds("changes-list")
            .expect("the list is drawn");
        assert!(list.size.height > px(0.0) && list.size.width > px(0.0));
        assert!(
            stage(&mut app).is_some(),
            "the pane is drawn at 40% or more"
        );
        app.cx.executor().advance_clock(Duration::from_millis(50));
        app.act(|_, window, _| window.refresh());
    }
    assert_eq!(stage(&mut app), Some(6), "the fade ends fully opaque");
}

#[gpui::test]
fn selecting_a_file_loads_the_diff_sources_of_its_group(cx: &mut TestAppContext) {
    // TEST_POINT: staged files diff HEAD to index, unstaged index to work tree, untracked empty to work tree.
    let repo = dirty("changes-diff");
    let mut app = launch(cx, &repo);
    to_changes(&mut app);
    for (group, path, caption) in [
        (Group::Staged, "greeting.txt", "HEAD → index"),
        (Group::Changes, "config.json", "Index → working tree"),
        (Group::Untracked, "new_file.txt", "Untracked → working tree"),
    ] {
        app.act(|s, _, cx| s.select_change(key(group, path), cx));
        let (title, shown) = diff_of(&mut app);
        assert_eq!(title.as_deref(), Some(path));
        assert_eq!(shown.as_deref(), Some(caption));
    }
}

#[gpui::test]
fn stage_unstage_and_the_group_buttons_move_files_between_groups(cx: &mut TestAppContext) {
    // TEST_POINT: each stage action must change the real index and the regrouped list agree.
    let repo = dirty("changes-stage");
    let mut app = launch(cx, &repo);
    to_changes(&mut app);
    app.act(|s, _, cx| s.toggle_stage(&key(Group::Changes, "config.json"), cx));
    app.wait_idle();
    assert_eq!(index(&repo), ["config.json", "greeting.txt"]);
    assert_eq!(rows(&mut app)[0], "Staged changes:2");
    assert_eq!(app.note(), Some(("Staged 1 file.".into(), false)));

    app.act(|s, _, cx| s.toggle_stage(&key(Group::Staged, "greeting.txt"), cx));
    app.wait_idle();
    assert_eq!(index(&repo), ["config.json"]);

    app.act(|s, _, cx| s.stage_group(Group::Untracked, cx));
    app.wait_idle();
    app.act(|s, _, cx| s.stage_group(Group::Changes, cx));
    app.wait_idle();
    assert_eq!(
        index(&repo),
        ["config.json", "greeting.txt", "new_file.txt"]
    );
    assert_eq!(
        rows(&mut app),
        [
            "Staged changes:3",
            "  config.json",
            "  greeting.txt",
            "  new_file.txt"
        ]
    );

    app.act(|s, _, cx| s.stage_group(Group::Staged, cx));
    app.wait_idle();
    assert!(index(&repo).is_empty());
    assert_eq!(app.read(|s, _| s.work.staged), 0);
}

#[gpui::test]
fn discard_and_delete_ask_first_and_then_act(cx: &mut TestAppContext) {
    // TEST_POINT: discarding unstaged edits and deleting an untracked file are destructive; nothing may happen before the confirm.
    let repo = dirty("changes-discard");
    let mut app = launch(cx, &repo);
    to_changes(&mut app);
    app.act(|s, window, cx| s.discard_change(&key(Group::Changes, "config.json"), window, cx));
    assert!(app.read(|s, _| matches!(&s.ops.dialog, Some(Dialog::Confirm { confirm, .. }) if confirm == "Discard changes")));
    assert!(
        std::fs::read_to_string(repo.path().join("config.json"))
            .unwrap()
            .contains("unstaged")
    );
    app.confirm();
    assert!(
        std::fs::read_to_string(repo.path().join("config.json"))
            .unwrap()
            .contains("main")
    );
    assert!(!rows(&mut app).contains(&"Changes:1".to_string()));

    app.act(|s, window, cx| s.discard_change(&key(Group::Untracked, "new_file.txt"), window, cx));
    assert!(app.read(|s, _| matches!(&s.ops.dialog, Some(Dialog::Confirm { confirm, .. }) if confirm == "Delete file")));
    assert!(repo.path().join("new_file.txt").exists());
    app.confirm();
    assert!(!repo.path().join("new_file.txt").exists());
    assert_eq!(rows(&mut app), ["Staged changes:1", "  greeting.txt"]);
}

#[gpui::test]
fn the_highlight_does_not_glide_when_a_stage_reorders_the_rows(cx: &mut TestAppContext) {
    // TEST_POINT: a rebuilt list starts a fresh glide, so the selection lands on its new row without sliding there.
    let repo = dirty("changes-glide");
    let mut app = launch(cx, &repo);
    to_changes(&mut app);
    app.act(|s, _, cx| s.select_change(key(Group::Changes, "config.json"), cx));
    app.act(|_, window, _| window.refresh());
    assert_eq!(app.read(|s, _| s.changes.glide.row()), Some(3));
    app.act(|s, _, cx| s.toggle_stage(&key(Group::Changes, "config.json"), cx));
    app.wait_idle();
    app.act(|_, window, _| window.refresh());
    assert_eq!(rows(&mut app)[1], "  config.json");
    let glide = app.read(|s, _| s.changes.glide.clone());
    assert_eq!(glide.row(), Some(1));
    assert!(!glide.moving(std::time::Instant::now()));
}
