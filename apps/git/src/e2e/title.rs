use gpui::{KeyUpEvent, Keystroke, Modifiers, TestAppContext};

use super::fixture::Repo;
use super::launch;
use crate::ui::changes::LeftMode;
use crate::ui::ops_ui::OpAction;

fn labels(app: &mut super::App) -> (String, String) {
    app.read(|s, _| {
        let sync = s.sync();
        (sync.pull, sync.push)
    })
}

fn pair(pull: &str, push: &str) -> (String, String) {
    (pull.into(), push.into())
}

#[gpui::test]
fn the_title_shows_branch_change_counts_and_ahead_behind(cx: &mut TestAppContext) {
    // TEST_POINT: the title text is the only place the user sees where HEAD is and how far it is from the upstream.
    let (_bare, seed, local) = Repo::remote_pair("title-status");
    local.write("mine.txt", "mine\n");
    local.commit("Local commit");
    seed.write("theirs.txt", "theirs\n");
    seed.commit("Upstream commit");
    seed.git(&["push", "-q"]);
    local.write("base.txt", "edited\n");
    local.write("fresh.txt", "fresh\n");
    let mut app = launch(cx, &local);
    assert_eq!(app.read(|s, _| s.head_label()), "main");
    assert_eq!(
        app.read(|s, _| s.changes()),
        (
            "2 changes".to_string(),
            "1 not staged, 1 untracked".to_string()
        )
    );
    assert_eq!(labels(&mut app), pair("Pull", "Push ↑1"));
    app.act(|s, _, cx| s.run_op(OpAction::Fetch, cx));
    app.wait_idle();
    assert_eq!(labels(&mut app), pair("Pull ↓1", "Push ↑1"));
    assert_eq!(
        app.read(|s, _| s.sync().pull_tip),
        "Fast-forward from origin/main: 1 commit to pull"
    );
    local.git(&["add", "base.txt"]);
    app.press("f5");
    app.wait_idle();
    assert_eq!(
        app.read(|s, _| s.changes()),
        ("2 changes".to_string(), "1 staged, 1 untracked".to_string())
    );
}

#[gpui::test]
fn picking_a_local_branch_checks_it_out(cx: &mut TestAppContext) {
    // TEST_POINT: the picker's Enter must check out the first matching branch that is not the current one.
    let repo = Repo::new("pick-local");
    let mut app = launch(cx, &repo);
    app.act(|s, window, cx| s.open_picker(window, cx));
    assert!(app.read(|s, _| s.chrome.picker.is_some()));
    app.type_text("release");
    app.press("enter");
    app.wait_idle();
    assert_eq!(repo.git(&["branch", "--show-current"]), "release");
    assert_eq!(app.read(|s, _| s.head_label()), "release");
    assert!(app.read(|s, _| s.chrome.picker.is_none()));
    assert_eq!(app.note(), Some(("Switched to release.".into(), false)));
}

#[gpui::test]
fn picking_a_remote_branch_creates_a_tracking_branch(cx: &mut TestAppContext) {
    // TEST_POINT: a remote-only branch must become a local branch that tracks it, not a detached HEAD.
    let (_bare, seed, local) = Repo::remote_pair("pick-remote");
    seed.git(&["switch", "-q", "-c", "topic"]);
    seed.write("topic.txt", "topic\n");
    seed.commit("Topic work");
    seed.git(&["push", "-q", "-u", "origin", "topic"]);
    local.git(&["fetch", "-q"]);
    let mut app = launch(cx, &local);
    app.act(|s, window, cx| s.open_picker(window, cx));
    app.type_text("origin/topic");
    app.press("enter");
    app.wait_idle();
    assert_eq!(local.git(&["branch", "--show-current"]), "topic");
    assert_eq!(
        local.git(&["rev-parse", "--abbrev-ref", "topic@{upstream}"]),
        "origin/topic"
    );
    assert_eq!(app.read(|s, _| s.head_label()), "topic");
}

#[gpui::test]
fn fetch_prunes_a_remote_branch_deleted_upstream(cx: &mut TestAppContext) {
    // TEST_POINT: Fetch passes --prune, so a branch deleted on the remote must vanish from the tree.
    let (_bare, seed, local) = Repo::remote_pair("fetch-prune");
    seed.git(&["push", "-q", "origin", "main:gone"]);
    local.git(&["fetch", "-q"]);
    let mut app = launch(cx, &local);
    let remotes = |app: &mut super::App| {
        app.read(|s, _| {
            s.refs
                .remotes
                .iter()
                .map(|r| r.name.clone())
                .collect::<Vec<_>>()
        })
    };
    assert!(remotes(&mut app).contains(&"origin/gone".to_string()));
    seed.git(&["push", "-q", "origin", "--delete", "gone"]);
    app.act(|s, _, cx| s.run_op(OpAction::Fetch, cx));
    app.wait_idle();
    assert!(!remotes(&mut app).contains(&"origin/gone".to_string()));
    assert!(
        local
            .git_any(&["branch", "-r"])
            .lines()
            .all(|l| !l.contains("gone"))
    );
    assert_eq!(app.note(), Some(("Fetched and pruned.".into(), false)));
}

#[gpui::test]
fn pushing_a_branch_without_an_upstream_sets_it(cx: &mut TestAppContext) {
    // TEST_POINT: the first push of a new branch must pass -u so the title then shows tracking info.
    let (bare, _seed, local) = Repo::remote_pair("push-new");
    local.git(&["switch", "-q", "-c", "newb"]);
    local.write("newb.txt", "new\n");
    local.commit("New branch work");
    let mut app = launch(cx, &local);
    assert_eq!(
        app.read(|s, _| s.sync().push_tip),
        "Push this branch and set its upstream"
    );
    app.act(|s, _, cx| {
        let has_upstream = s.head_ref().is_some_and(|r| r.upstream.is_some());
        let branch = s.head.branch.clone().unwrap();
        s.run_op(
            OpAction::Push {
                branch,
                has_upstream,
            },
            cx,
        )
    });
    app.wait_idle();
    assert_eq!(
        bare.git(&["rev-parse", "newb"]),
        local.git(&["rev-parse", "HEAD"])
    );
    assert_eq!(local.git(&["config", "branch.newb.remote"]), "origin");
    assert_eq!(labels(&mut app), pair("Pull", "Push"));
    assert_eq!(
        app.read(|s, _| s.sync().push_tip),
        "Push to origin/newb; nothing to push"
    );
}

#[gpui::test]
fn the_changes_count_opens_the_changes_list(cx: &mut TestAppContext) {
    // TEST_POINT: the title's change count is a button; a click must switch the left panel to Changes.
    let repo = Repo::new("title-changes");
    repo.write("fresh.txt", "fresh\n");
    let mut app = launch(cx, &repo);
    app.settle();
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Branches));
    let button = app
        .cx
        .debug_bounds("title-changes")
        .expect("the changes count is drawn");
    app.cx.simulate_click(button.center(), Modifiers::none());
    app.settle();
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Changes));
}

fn press_caret(app: &mut super::App) {
    app.act(|s, window, cx| {
        let caret = s
            .chrome
            .pull_caret
            .clone()
            .expect("the pull caret is drawn");
        window.focus(&caret, cx);
    });
    app.press("enter");
    app.cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("enter").unwrap(),
    });
    app.settle();
}

#[gpui::test]
fn the_disabled_pull_caret_opens_no_menu(cx: &mut TestAppContext) {
    // TEST_POINT: a caret drawn disabled (no upstream) must ignore both a click and Enter.
    let repo = Repo::new("caret-disabled");
    let mut app = launch(cx, &repo);
    app.settle();
    let caret = app.cx.debug_bounds("title-pull-menu").unwrap();
    app.cx.simulate_click(caret.center(), Modifiers::none());
    app.settle();
    assert!(!app.menu_open());
    press_caret(&mut app);
    assert!(!app.menu_open());
}

#[gpui::test]
fn enter_on_the_enabled_pull_caret_opens_its_menu(cx: &mut TestAppContext) {
    // TEST_POINT: the caret listens on click, so keyboard activation must open the menu too.
    let (_bare, _seed, local) = Repo::remote_pair("caret-enabled");
    let mut app = launch(cx, &local);
    app.settle();
    assert!(!app.menu_open());
    press_caret(&mut app);
    assert!(app.menu_open());
}

#[gpui::test]
fn operations_are_refused_while_one_runs(cx: &mut TestAppContext) {
    // TEST_POINT: the title buttons render disabled from busy(); a second operation started during the first must not replace it.
    let repo = Repo::new("busy-title");
    let mut app = launch(cx, &repo);
    let running = app.act(|s, window, cx| {
        s.run_op(OpAction::Fetch, cx);
        assert!(s.busy());
        s.run_op(OpAction::Checkout("release".into()), cx);
        s.open_repo_switch(window, cx);
        (s.ops.running.clone(), s.switcher.is_some())
    });
    assert_eq!(running.0.as_deref(), Some("Fetching..."));
    assert!(!running.1);
    app.wait_idle();
    assert_eq!(repo.git(&["branch", "--show-current"]), "main");
    assert!(!app.read(|s, _| s.busy()));
}
