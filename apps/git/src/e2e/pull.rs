use gpui::{TestAppContext, point, px};

use super::fixture::Repo;
use super::launch;
use crate::git::ops::PullMode;
use crate::ui::ops_ui::OpAction;

fn upstream_only(test: &str) -> (Repo, Repo, Repo) {
    let (bare, seed, local) = Repo::remote_pair(test);
    seed.write("up.txt", "up\n");
    seed.commit("Upstream change");
    seed.git(&["push", "-q"]);
    (bare, seed, local)
}

fn diverged(test: &str) -> (Repo, Repo, Repo) {
    let (bare, seed, local) = upstream_only(test);
    local.write("mine.txt", "mine\n");
    local.commit("Local change");
    (bare, seed, local)
}

fn pull_from_menu(app: &mut super::App, position: usize) {
    app.act(|s, window, cx| s.open_pull_menu(point(px(0.0), px(0.0)), window, cx));
    assert!(app.menu_open());
    app.menu_pick(position);
    app.wait_idle();
}

#[gpui::test]
fn pull_fast_forwards_when_only_the_upstream_moved(cx: &mut TestAppContext) {
    // TEST_POINT: the plain Pull button is fast-forward only and must bring the upstream commit in.
    let (_bare, _seed, local) = upstream_only("pull-ff");
    let mut app = launch(cx, &local);
    app.act(|s, _, cx| s.run_op(OpAction::Pull(PullMode::FastForward), cx));
    app.wait_idle();
    assert_eq!(local.subjects(&["-1"]), ["Upstream change"]);
    assert_eq!(
        app.note(),
        Some(("Pulled with fast-forward.".into(), false))
    );
    let sync = app.read(|s, _| s.sync());
    assert_eq!((sync.pull.as_str(), sync.push.as_str()), ("Pull", "Push"));
}

#[gpui::test]
fn pull_with_rebase_replays_local_commits_on_the_upstream(cx: &mut TestAppContext) {
    // TEST_POINT: the second pull-menu entry must rebase, leaving a linear history with the local commit on top.
    let (_bare, _seed, local) = diverged("pull-rebase");
    let mut app = launch(cx, &local);
    pull_from_menu(&mut app, 2);
    assert_eq!(local.subjects(&["-2"]), ["Local change", "Upstream change"]);
    assert_eq!(local.count(&["--merges", "HEAD"]), 0);
    assert_eq!(app.note(), Some(("Pulled with rebase.".into(), false)));
}

#[gpui::test]
fn pull_with_merge_creates_a_merge_commit(cx: &mut TestAppContext) {
    // TEST_POINT: the third pull-menu entry must merge with --no-ff semantics when histories diverged.
    let (_bare, _seed, local) = diverged("pull-merge");
    let mut app = launch(cx, &local);
    pull_from_menu(&mut app, 3);
    assert_eq!(local.count(&["--merges", "HEAD"]), 1);
    assert_eq!(app.note(), Some(("Pulled with merge.".into(), false)));
}

#[gpui::test]
fn diverged_fast_forward_pull_shows_the_error_note(cx: &mut TestAppContext) {
    // TEST_POINT: a refused fast-forward must surface as an error note and leave the branch untouched.
    let (_bare, _seed, local) = diverged("pull-diverged");
    let before = local.git(&["rev-parse", "HEAD"]);
    let mut app = launch(cx, &local);
    app.act(|s, _, cx| s.run_op(OpAction::Pull(PullMode::FastForward), cx));
    app.wait_idle();
    let (text, error) = app.note().expect("a note is shown");
    assert!(
        error && text.contains("diverged") && text.contains("rebase or merge"),
        "{text}"
    );
    assert_eq!(local.git(&["rev-parse", "HEAD"]), before);
}
