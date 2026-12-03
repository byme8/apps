use gpui::TestAppContext;

use super::drive::StateDir;
use super::fixture::Repo;
use super::launch;
use crate::recent;

#[gpui::test]
fn arrow_keys_move_the_picker_selection_and_enter_checks_it_out(cx: &mut TestAppContext) {
    // TEST_POINT: Enter must check out the highlighted branch, not the first match, and the keys skip the current branch.
    let repo = Repo::new("pick-arrows");
    let mut app = launch(cx, &repo);
    app.act(|s, window, cx| s.open_picker(window, cx));
    let open: Vec<String> = app.read(|s, cx| {
        s.choices(cx)
            .into_iter()
            .filter(|c| !c.current)
            .map(|c| c.name)
            .collect()
    });
    assert!(open.len() >= 2, "{open:?}");
    let selected = |app: &mut super::App| app.read(|s, cx| s.picker_selected(cx));
    assert_eq!(selected(&mut app), Some(open[0].clone()));
    app.press("down");
    assert_eq!(selected(&mut app), Some(open[1].clone()));
    app.press("up");
    assert_eq!(selected(&mut app), Some(open[0].clone()));
    app.press("up");
    assert_eq!(selected(&mut app), Some(open[0].clone()));
    app.press("down");
    app.press("enter");
    app.wait_idle();
    assert_eq!(repo.git(&["branch", "--show-current"]), open[1]);
    assert_eq!(app.read(|s, _| s.head_label()), open[1]);
    assert!(app.read(|s, _| s.chrome.picker.is_none()));
}

#[gpui::test]
fn arrow_keys_move_the_switcher_selection_and_enter_opens_it(cx: &mut TestAppContext) {
    // TEST_POINT: Enter must open the highlighted repository, not the first one listed.
    let repos = [
        Repo::new("switch-arrows-a"),
        Repo::new("switch-arrows-b"),
        Repo::new("switch-arrows-c"),
    ];
    let state = StateDir::new("switch-arrows");
    let mut app = launch(cx, &repos[0]);
    app.with_state(&state);
    for r in &repos {
        let path = r.path().to_path_buf();
        app.act(|s, _, cx| s.open_repo(path, cx));
        app.wait_idle();
    }
    app.wait("three recorded repositories", |s| s.recent.len() == 3);
    app.act(|s, window, cx| s.open_repo_switch(window, cx));
    let listed = app.read(|s, cx| s.switch_choices(cx));
    assert_eq!(listed.len(), 2);
    assert!(recent::same(&listed[0].path, repos[1].path()));
    let selected = |app: &mut super::App| app.read(|s, cx| s.switch_selected(cx).map(|r| r.path));
    assert_eq!(selected(&mut app), Some(listed[0].path.clone()));
    app.press("down");
    assert_eq!(selected(&mut app), Some(listed[1].path.clone()));
    app.press("enter");
    app.wait("the highlighted repository", |s| {
        s.repo
            .as_ref()
            .is_some_and(|r| recent::same(r, repos[0].path()))
            && !s.meta_loading
    });
    assert!(app.read(|s, _| s.switcher.is_none()));
}
