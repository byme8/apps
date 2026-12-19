use gpui::TestAppContext;

use super::fixture::Repo;
use super::{App, launch};
use crate::ui::changes::LeftMode;

fn open(app: &mut App, dir: &Repo) {
    let path = dir.path().to_path_buf();
    app.act(|s, _, cx| s.open_path(path.clone(), true, cx));
    app.wait("the folder's files", |s| {
        s.repo.as_ref() == Some(&path) && !s.files.rows.is_empty()
    });
}

fn file_rows(app: &mut App) -> Vec<String> {
    app.read(|s, _| s.files.rows.iter().map(|r| r.entry.rel.clone()).collect())
}

#[gpui::test]
fn a_folder_that_is_not_a_repository_opens_on_its_own_files(cx: &mut TestAppContext) {
    // TEST_POINT: a folder holding one repository deep inside opens on the folder, not on that repository.
    let dir = Repo::empty("plain-one");
    std::fs::create_dir_all(dir.path().join("deep")).unwrap();
    dir.git(&["init", "-q", "-b", "main", "deep/only"]);
    dir.git(&["-C", "deep/only", "commit", "--allow-empty", "-qm", "b"]);
    std::fs::write(dir.path().join("readme.txt"), "hello\n").unwrap();
    let host = Repo::new("plain-one-host");
    let mut app = launch(cx, &host);
    open(&mut app, &dir);

    let (first, second) = app.read(|s, _| {
        let ws = s.workspace.as_ref().unwrap();
        (ws.repos[0].clone(), ws.repos[1].clone())
    });
    assert!(first.is_folder() && first.path == dir.path() && first.depth == 0);
    assert!(second.path.ends_with("only") && second.depth == 1 && second.opens());
    assert!(app.read(|s, _| s.plain_folder() && s.changes.mode == LeftMode::Files));
    assert_eq!(file_rows(&mut app), ["deep", "readme.txt"]);
    app.settle();
    assert!(app.cx.debug_bounds("crumb-repo").is_some());
    assert!(app.cx.debug_bounds("crumb-branch").is_none());

    app.act(|s, window, cx| s.set_left_mode(LeftMode::Changes, window, cx));
    assert!(app.read(|s, _| s.changes.mode == LeftMode::Files));
    app.act(|s, _, cx| s.refresh(cx));
    app.settle();
    assert!(app.read(|s, _| s.ops.note.is_none() && s.log.commits.is_empty()));

    app.act(|s, _, cx| s.set_dir_open("deep", true, cx));
    app.wait("the deep folder", |s| s.files.row_of("deep/only").is_some());
    let nested = dir.path().join("deep").join("only");
    let found = app.read(|s, _| s.workspace.as_ref().unwrap().find(&nested).is_some());
    assert!(found, "the nested folder is a repository of the workspace");
    app.act(|s, window, cx| s.enter_repo(nested.clone(), None, None, window, cx));
    app.wait("the nested repository", |s| {
        s.repo.as_ref() == Some(&nested) && !s.meta_loading && s.head.hash.is_some()
    });
    assert!(app.read(|s, _| !s.plain_folder()));

    app.act(|s, window, cx| s.back_to_folder(window, cx));
    assert!(app.read(|s, _| s.at_folder()));
    let root = dir.path().to_path_buf();
    app.act(|s, window, cx| s.enter_repo(root.clone(), None, None, window, cx));
    assert!(app.read(|s, _| s.plain_folder() && s.changes.mode == LeftMode::Files));
}

#[gpui::test]
fn a_folder_without_repositories_still_opens(cx: &mut TestAppContext) {
    // TEST_POINT: a folder holding no repository opens as the folder alone instead of an error.
    let dir = Repo::empty("plain-none");
    std::fs::write(dir.path().join("notes.md"), "# notes\n").unwrap();
    let host = Repo::new("plain-none-host");
    let mut app = launch(cx, &host);
    open(&mut app, &dir);
    let count = app.read(|s, _| s.workspace.as_ref().map(|w| w.repos.len()));
    assert_eq!(count, Some(1));
    assert!(app.read(|s, _| s.plain_folder() && s.repos_shown()));
    assert_eq!(file_rows(&mut app), ["notes.md"]);

    let missing = dir.path().join("missing");
    app.act(|s, _, cx| s.open_path(missing, true, cx));
    app.wait("the refusal", |s| s.ops.note.is_some());
    let note = app.read(|s, _| s.ops.note.clone().unwrap());
    assert!(note.0.ends_with("is not a folder.") && note.1, "{note:?}");
}

#[gpui::test]
fn a_folder_that_becomes_a_repository_reopens_as_one(cx: &mut TestAppContext) {
    // TEST_POINT: `git init` in an open folder and a rescan leave one root row, the repository.
    let dir = Repo::empty("plain-init");
    std::fs::write(dir.path().join("a.txt"), "a\n").unwrap();
    let host = Repo::new("plain-init-host");
    let mut app = launch(cx, &host);
    open(&mut app, &dir);
    let git_actions = app.read(|_, _| {
        let all = crate::ui::search_actions::catalog();
        crate::ui::search_actions::rank_actions("", false)
            .iter()
            .any(|&i| all[i].group == "Git")
    });
    assert!(!git_actions, "a plain folder offers no Git actions");

    dir.git(&["init", "-q", "-b", "main"]);
    dir.git(&["commit", "--allow-empty", "-qm", "first"]);
    app.act(|s, _, cx| s.rescan_workspace(cx));
    let path = dir.path().to_path_buf();
    app.wait("the repository", |s| {
        s.repo.as_ref() == Some(&path) && !s.plain_folder() && s.head.hash.is_some()
    });
    let folders = app.read(|s, _| {
        s.workspace
            .as_ref()
            .map_or(0, |w| w.repos.iter().filter(|r| r.is_folder()).count())
    });
    assert_eq!(folders, 0);
}
