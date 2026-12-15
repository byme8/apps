use gpui::TestAppContext;

use super::fixture::Repo;
use super::launch;

const FEATURE: &str = "refs/heads/feature/greetings";

#[gpui::test]
fn opening_a_repository_lists_branches_tags_and_the_whole_log(cx: &mut TestAppContext) {
    let repo = Repo::new("open");
    let mut app = launch(cx, &repo);
    let (labels, head_rows, head_index, rows) = app.read(|s, _| {
        let labels: Vec<(String, usize)> = s
            .branch_rows
            .iter()
            .map(|r| (r.label.clone(), r.depth))
            .collect();
        let head_rows: Vec<String> = s
            .branch_rows
            .iter()
            .filter(|r| r.leaf.as_ref().is_some_and(|l| l.is_head))
            .map(|r| r.key.clone())
            .collect();
        (labels, head_rows, s.log.head_index, s.log.len())
    });
    for wanted in [
        "Local",
        "main",
        "feature",
        "greetings",
        "release",
        "Tags",
        "v1.1.0",
    ] {
        assert!(
            labels.iter().any(|(l, _)| l == wanted),
            "{wanted} is missing from {labels:?}"
        );
    }
    let at = |name: &str| labels.iter().position(|(l, _)| l == name).unwrap();
    assert!(at("Local") < at("main") && at("main") < at("Tags") && at("Tags") < at("v1.1.0"));
    assert_eq!(head_rows, ["refs/heads/main"]);
    assert_eq!(rows, repo.count(&["--branches", "--tags", "HEAD"]));
    let head = app.read(|s, _| s.head.hash.clone().unwrap());
    assert_eq!(head, repo.git(&["rev-parse", "HEAD"]));
    let marked = app.read(|s, _| s.log.head_index.map(|i| s.log.commits[i].hash.clone()));
    assert_eq!(head_index.is_some(), marked.is_some());
    assert_eq!(marked.as_deref(), Some(head.as_str()));
}

#[gpui::test]
fn selecting_a_branch_scopes_the_log_to_it(cx: &mut TestAppContext) {
    let repo = Repo::new("scope");
    let mut app = launch(cx, &repo);
    for (key, rev) in [
        ("refs/heads/release", "refs/heads/release"),
        (FEATURE, FEATURE),
    ] {
        let expected = repo.count(&[rev]);
        app.act(|s, _, cx| s.activate_branch(key, cx));
        app.wait("the scoped log", move |s| {
            !s.log.loading && s.scope_key == key
        });
        assert_eq!(app.read(|s, _| s.log.len()), expected, "{key}");
    }
    app.act(|s, _, cx| s.activate_branch("all", cx));
    app.wait("the whole log", |s| !s.log.loading && s.scope_key == "all");
    assert_eq!(
        app.read(|s, _| s.log.len()),
        repo.count(&["--branches", "--tags", "HEAD"])
    );
}

#[gpui::test]
fn the_log_filter_narrows_rows_and_escape_clears_it(cx: &mut TestAppContext) {
    let repo = Repo::new("filter");
    let mut app = launch(cx, &repo);
    let all = app.read(|s, _| s.log.len());
    let expected = repo
        .subjects(&["--branches", "--tags", "HEAD"])
        .iter()
        .filter(|s| s.contains("typo"))
        .count();
    assert!(expected > 0 && expected < all);
    app.act(|s, window, cx| s.log_filter.update(cx, |f, cx| f.focus(window, cx)));
    app.type_text("typo");
    assert_eq!(
        app.read(|s, _| (s.log.filtered(), s.log.len())),
        (true, expected)
    );
    app.press("escape");
    assert_eq!(
        app.read(|s, cx| (
            s.log.filtered(),
            s.log.len(),
            s.log_filter.read(cx).text().to_owned()
        )),
        (false, all, String::new())
    );
}

#[gpui::test]
fn selecting_a_commit_shows_its_details_and_first_diff(cx: &mut TestAppContext) {
    let repo = Repo::new("details");
    let mut app = launch(cx, &repo);
    let subject = "Add new feature and drop old file";
    let index = app
        .read(|s, _| s.log.commits.iter().position(|c| c.subject == subject))
        .expect("the commit is listed");
    app.act(|s, _, cx| s.select_commit(index, cx));
    app.wait("the commit details", |s| {
        s.details
            .ready()
            .is_some_and(|d| d.message.starts_with("Add new feature"))
    });
    let (message, files, selected) = app.read(|s, _| {
        let d = s.details.ready().unwrap();
        (
            d.message.clone(),
            d.files.iter().map(|f| f.path.clone()).collect::<Vec<_>>(),
            s.file_sel,
        )
    });
    assert_eq!(message, subject);
    let hash = app.read(|s, _| s.log.commits[index].hash.clone());
    let expected: Vec<String> = repo
        .git(&["diff-tree", "--no-commit-id", "--name-only", "-r", &hash])
        .lines()
        .map(str::to_string)
        .collect();
    let mut seen = files.clone();
    seen.sort();
    assert_eq!(seen, expected);
    assert_eq!(seen, ["docs/new_feature.txt", "old.txt"]);
    assert_eq!(selected, Some(0));
    let diff = app
        .read(|s, _| s.diff.clone())
        .expect("the diff pane exists");
    for _ in 0..200 {
        app.settle();
        if app.read(|_, cx| diff.read(cx).probe_ready()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let (ready, title) =
        app.read(|_, cx| (diff.read(cx).probe_ready(), diff.read(cx).probe_title()));
    assert!(ready, "the first file's diff did not load");
    assert_eq!(title.as_deref(), Some(files[0].as_str()));
}

#[gpui::test]
fn refresh_picks_up_a_new_commit(cx: &mut TestAppContext) {
    let repo = Repo::new("refresh");
    let mut app = launch(cx, &repo);
    let before = app.read(|s, _| s.log.len());
    repo.write("fresh.txt", "fresh\n");
    repo.commit("A commit made while the app is open");
    app.cx.dispatch_action(crate::ui::keys::Refresh);
    app.wait("the refreshed log", |s| !s.log.loading && !s.meta_loading);
    assert_eq!(app.read(|s, _| s.log.len()), before + 1);
    assert_eq!(
        app.read(|s, _| s.log.len()),
        repo.count(&["--branches", "--tags", "HEAD"])
    );
}
