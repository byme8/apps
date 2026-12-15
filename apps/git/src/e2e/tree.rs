use std::collections::HashSet;

use gpui::TestAppContext;

use super::drive::StateDir;
use super::fixture::Repo;
use super::launch;

fn open(app: &mut super::App, repo: &Repo) {
    let path = repo.path().to_path_buf();
    app.act(|s, _, cx| s.open_repo(path, cx));
    app.wait("the repository to load", |s| {
        !s.meta_loading && !s.log.loading && !s.tree_pending && s.head.hash.is_some()
    });
}

fn has_row(app: &mut super::App, label: &str) -> bool {
    app.read(|s, _| s.branch_rows.iter().any(|r| r.label == label))
}

#[gpui::test]
fn collapsed_groups_survive_switching_repositories_and_back(cx: &mut TestAppContext) {
    // TEST_POINT: collapse state is stored per repository; switching away must neither lose it nor leak it into the other repository.
    let (a, b) = (Repo::new("tree-a"), Repo::new("tree-b"));
    let state = StateDir::new("tree");
    let mut app = launch(cx, &a);
    app.with_state(&state);
    open(&mut app, &a);
    assert!(has_row(&mut app, "main") && has_row(&mut app, "v1.1.0"));
    app.act(|s, _, cx| s.toggle_folder("local", cx));
    app.act(|s, _, cx| s.toggle_folder("tags", cx));
    assert!(!has_row(&mut app, "main") && !has_row(&mut app, "v1.1.0"));

    open(&mut app, &b);
    assert!(app.read(|s, _| s.collapsed.is_empty()));
    assert!(has_row(&mut app, "main"));

    open(&mut app, &a);
    let collapsed = app.read(|s, _| s.collapsed.clone());
    assert_eq!(
        collapsed,
        HashSet::from(["local".to_string(), "tags".to_string()])
    );
    assert!(!has_row(&mut app, "main") && !has_row(&mut app, "v1.1.0"));
    assert!(has_row(&mut app, "Local") && has_row(&mut app, "Tags"));
}

#[gpui::test]
fn switching_the_log_scope_never_shows_an_empty_log_in_between(cx: &mut TestAppContext) {
    // TEST_POINT: the old rows must stay until the new stream's first chunk replaces them, so the list never flashes empty.
    let repo = Repo::new("log-flash");
    let mut app = launch(cx, &repo);
    let mut seen = Vec::new();
    for key in ["refs/heads/release", "refs/heads/feature/greetings", "all"] {
        app.act(|s, _, cx| s.activate_branch(key, cx));
        for _ in 0..400 {
            app.settle();
            let (len, done) = app.read(|s, _| (s.log.len(), !s.log.loading && s.scope_key == key));
            seen.push(len);
            if done {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
    assert_eq!(
        app.read(|s, _| s.log.len()),
        repo.count(&["--branches", "--tags", "HEAD"])
    );
}

#[gpui::test]
fn rapid_scope_switches_leave_only_the_last_stream(cx: &mut TestAppContext) {
    // TEST_POINT: streams of superseded scopes must be dropped, or their commits would be appended to the last scope's list.
    let repo = Repo::new("log-rapid");
    let mut app = launch(cx, &repo);
    let before = app.read(|s, _| s.log_gen);
    app.act(|s, _, cx| {
        for key in [
            "refs/heads/release",
            "refs/heads/feature/greetings",
            "refs/heads/main",
            "refs/heads/release",
        ] {
            s.activate_branch(key, cx);
        }
    });
    app.wait("the last scope", |s| {
        !s.log.loading && s.scope_key == "refs/heads/release"
    });
    assert_eq!(app.read(|s, _| s.log_gen), before + 4);
    let hashes = app.read(|s, _| {
        s.log
            .commits
            .iter()
            .map(|c| c.hash.clone())
            .collect::<Vec<_>>()
    });
    let unique: HashSet<&String> = hashes.iter().collect();
    assert_eq!(unique.len(), hashes.len());
    assert_eq!(hashes.len(), repo.count(&["refs/heads/release"]));
    let log = repo.git(&["log", "--format=%H", "refs/heads/release"]);
    assert!(hashes.iter().all(|h| log.contains(h.as_str())));
}
