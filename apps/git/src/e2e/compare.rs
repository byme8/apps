use std::collections::BTreeSet;

use gpui::TestAppContext;

use super::App;
use super::fixture::Repo;
use super::launch;
use crate::ui::shell::View;

const MAIN: &str = "refs/heads/main";
const FEATURE: &str = "refs/heads/feature/greetings";

fn set(text: String) -> BTreeSet<String> {
    text.lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

fn conflicted_by_git(repo: &Repo) -> BTreeSet<String> {
    let out = repo.git_any(&["merge-tree", "--write-tree", "--name-only", MAIN, FEATURE]);
    set(out
        .lines()
        .skip(1)
        .take_while(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n"))
}

fn shown_paths(app: &mut App) -> BTreeSet<String> {
    app.compare(|c, _| c.probe_files().into_iter().map(|f| f.path).collect())
}

#[gpui::test]
fn comparing_two_branches_matches_git(cx: &mut TestAppContext) {
    let repo = Repo::new("compare");
    let mut app = launch(cx, &repo);
    app.open_compare(MAIN, FEATURE);
    assert!(app.view_is(View::Compare));

    assert_eq!(
        app.compare(|c, _| c.probe_only()),
        repo.marks(MAIN, FEATURE)
    );
    assert_eq!(
        app.compare(|c, _| c.probe_marked()),
        ["Fix typo in README", "Fix typo in README"]
    );

    let conflicts = app.compare(|c, _| c.probe_conflict_paths());
    assert_eq!(
        conflicts.iter().cloned().collect::<BTreeSet<_>>(),
        conflicted_by_git(&repo)
    );
    let files = app.compare(|c, _| c.probe_files());
    let n = conflicts.len();
    assert!(
        n > 0 && files[..n].iter().all(|f| f.conflict),
        "conflicting files come first: {files:?}"
    );
    let by_git = conflicted_by_git(&repo);
    assert!(
        files[n..]
            .iter()
            .all(|f| f.conflict == by_git.contains(&f.path)),
        "{files:?}"
    );

    app.compare(|c, cx| c.probe_select_file("greeting.txt", cx));
    assert!(app.compare(|c, _| c.probe_conflict_bar()));
    app.compare(|c, cx| c.probe_select_file("docs/new_feature.txt", cx));
    assert!(!app.compare(|c, _| c.probe_conflict_bar()));
}

#[gpui::test]
fn the_mode_switch_changes_the_file_set(cx: &mut TestAppContext) {
    let repo = Repo::new("modes");
    let mut app = launch(cx, &repo);
    app.open_compare(MAIN, FEATURE);
    let since_git = set(repo.git(&["diff", "--name-only", &format!("{MAIN}...{FEATURE}")]));
    let now_git = set(repo.git(&["diff", "--name-only", MAIN, FEATURE]));
    assert_ne!(since_git, now_git);

    assert!(app.compare(|c, _| c.probe_since_fork()));
    let since_shown = shown_paths(&mut app);
    assert_eq!(since_shown, since_git);

    app.compare(|c, cx| c.probe_set_since_fork(false, cx));
    app.wait_compare("the files versus now", |c, _| {
        c.probe_loaded() && !c.probe_since_fork()
    });
    let now_shown = shown_paths(&mut app);
    assert_eq!(now_shown, now_git);
    assert_ne!(since_shown, now_shown);
}

#[gpui::test]
fn clicking_a_commit_shows_it_and_back_returns_to_the_files(cx: &mut TestAppContext) {
    let repo = Repo::new("inspect");
    let mut app = launch(cx, &repo);
    app.open_compare(MAIN, FEATURE);
    let files = app.compare(|c, _| c.probe_files());
    let subject = "Add new feature and drop old file";
    let index = app
        .compare(|c, _| c.probe_subjects(true))
        .iter()
        .position(|s| s == subject)
        .unwrap();
    app.compare(|c, cx| c.probe_click_commit(true, index, cx));
    app.wait_compare("the commit details", |c, _| c.probe_inspected().is_some());
    let shown = app.compare(|c, _| c.probe_inspected()).unwrap();
    assert_eq!(shown.subject, subject);
    let expected = set(repo.git(&["diff-tree", "--no-commit-id", "--name-only", "-r", FEATURE]));
    assert_eq!(
        shown.files.iter().cloned().collect::<BTreeSet<_>>(),
        expected
    );
    assert!(app.compare(|c, _| c.probe_inspecting()));

    app.compare(|c, cx| c.probe_back(cx));
    assert!(!app.compare(|c, _| c.probe_inspecting()));
    assert_eq!(app.compare(|c, _| c.probe_files()), files);
}
