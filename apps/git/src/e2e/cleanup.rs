use gpui::{TestAppContext, point, px};

use super::fixture::Repo;
use super::launch;

fn branch_gone(seed: &Repo, local: &Repo, name: &str, own_commit: bool) {
    local.git(&["switch", "-q", "-c", name]);
    if own_commit {
        local.write(&format!("{name}.txt"), "x\n");
        local.commit(&format!("Work on {name}"));
    }
    local.git(&["push", "-q", "-u", "origin", name]);
    local.git(&["switch", "-q", "main"]);
    seed.git(&["fetch", "-q"]);
    seed.git(&["push", "-q", "origin", "--delete", name]);
    local.git(&["fetch", "-q", "--prune"]);
}

fn open_from_branch_actions(app: &mut super::App) {
    app.act(|s, window, cx| s.open_branch_actions(point(px(0.0), px(40.0)), window, cx));
    assert!(app.menu_open());
    app.menu_pick(2);
    app.wait("the cleanup list", |s| {
        s.cleanup().is_some_and(|c| c.list.is_some())
    });
}

fn listed(app: &mut super::App) -> Vec<(String, bool)> {
    app.read(|s, _| s.cleanup().and_then(|c| c.list.clone()))
        .expect("the list is loaded")
        .expect("the list has no error")
}

#[gpui::test]
fn cleanup_lists_only_merged_gone_branches_and_deletes_them(cx: &mut TestAppContext) {
    // TEST_POINT: Clean up must never offer a branch that is merely gone or merely merged, and Delete must remove exactly the listed ones.
    let (_bare, seed, local) = Repo::remote_pair("cleanup");
    branch_gone(&seed, &local, "merged-gone", false);
    branch_gone(&seed, &local, "unmerged-gone", true);
    local.git(&["branch", "merged-kept"]);
    let mut app = launch(cx, &local);
    open_from_branch_actions(&mut app);
    assert_eq!(listed(&mut app), [("merged-gone".to_string(), true)]);

    app.act(|s, _, cx| s.cleanup_delete(cx));
    app.wait_idle();
    let branches = local.git(&["branch", "--format=%(refname:short)"]);
    let branches: Vec<&str> = branches.lines().collect();
    assert!(!branches.contains(&"merged-gone"));
    assert!(branches.contains(&"unmerged-gone") && branches.contains(&"merged-kept"));
    assert_eq!(app.note(), Some(("Deleted 1 branch.".into(), false)));
    assert!(app.read(|s, _| s.ops.dialog.is_none()));
}

#[gpui::test]
fn cleanup_with_nothing_to_remove_shows_the_empty_list(cx: &mut TestAppContext) {
    // TEST_POINT: an empty result must still end the loading state so the empty note replaces the spinner.
    let repo = Repo::new("cleanup-empty");
    let mut app = launch(cx, &repo);
    open_from_branch_actions(&mut app);
    assert!(listed(&mut app).is_empty());
    app.act(|s, _, cx| s.cleanup_delete(cx));
    assert!(app.read(|s, _| s.cleanup().is_some() && !s.busy()));
}

#[gpui::test]
fn unticking_a_cleanup_row_keeps_that_branch(cx: &mut TestAppContext) {
    // TEST_POINT: only checked rows are deleted.
    let (_bare, seed, local) = Repo::remote_pair("cleanup-untick");
    branch_gone(&seed, &local, "one", false);
    branch_gone(&seed, &local, "two", false);
    let mut app = launch(cx, &local);
    open_from_branch_actions(&mut app);
    let rows = listed(&mut app);
    assert_eq!(rows.len(), 2);
    app.act(|s, _, cx| s.toggle_cleanup(0, cx));
    app.act(|s, _, cx| s.cleanup_delete(cx));
    app.wait_idle();
    let kept = rows[0].0.clone();
    let left = local.git(&["branch", "--format=%(refname:short)"]);
    assert!(left.lines().any(|l| l == kept));
    assert_eq!(left.lines().filter(|l| *l != "main").count(), 1);
}
