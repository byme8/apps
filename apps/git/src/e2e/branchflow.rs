use gpui::{TestAppContext, point, px};

use super::fixture::Repo;
use super::launch;
use crate::git::flow::FILE_NAME;
use crate::ui::dialogs::Dialog;

fn flow_group(app: &mut super::App) -> Vec<String> {
    app.read(|s, _| {
        let at = s.branch_rows.iter().position(|r| r.key == "flow");
        let Some(at) = at else { return Vec::new() };
        s.branch_rows[at + 1..]
            .iter()
            .take_while(|r| r.depth > 0)
            .map(|r| r.label.clone())
            .collect()
    })
}

fn chain(test: &str) -> Repo {
    let repo = Repo::empty(test);
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write("f.txt", "base\n");
    repo.commit("Base");
    for name in ["a", "b", "c"] {
        repo.git(&["switch", "-q", "-c", name, "main"]);
        let (file, text) = match name {
            "a" => ("a.txt", "a\n"),
            "b" => ("f.txt", "from b\n"),
            _ => ("f.txt", "from c\n"),
        };
        repo.write(file, text);
        repo.commit(&format!("Change on {name}"));
    }
    repo.git(&["switch", "-q", "main"]);
    repo.write(
        FILE_NAME,
        "branches:\n  a:\n    into: [b]\n  b:\n    into: [c]\n",
    );
    repo
}

#[gpui::test]
fn the_flow_group_follows_file_order_and_expands_patterns_sorted(cx: &mut TestAppContext) {
    // TEST_POINT: the Flow group is ordered by the file, and a pattern contributes its matches in sorted order.
    let repo = Repo::new("flow-order");
    repo.git(&["branch", "feature/b", "main"]);
    repo.git(&["branch", "feature/a", "main"]);
    repo.write(
        FILE_NAME,
        "branches:\n  release:\n    into: [main]\n  main:\n    can_merge_into: ['feature/*']\n",
    );
    let mut app = launch(cx, &repo);
    assert_eq!(
        flow_group(&mut app),
        [
            "release",
            "main",
            "feature/a",
            "feature/b",
            "feature/greetings"
        ]
    );
    repo.write(
        FILE_NAME,
        "branches:\n  main:\n    into: [release]\n  'feature/*':\n    into: [main]\n",
    );
    app.press("f5");
    app.wait_idle();
    assert_eq!(
        flow_group(&mut app),
        [
            "main",
            "feature/a",
            "feature/b",
            "feature/greetings",
            "release"
        ]
    );
}

#[gpui::test]
fn a_malformed_flow_file_shows_the_error_with_its_line(cx: &mut TestAppContext) {
    // TEST_POINT: a broken file must be reported with its line, not silently treated as no flow.
    let repo = Repo::new("flow-bad");
    repo.write(FILE_NAME, "branches:\n  release:\n    bogus: 1\n");
    let mut app = launch(cx, &repo);
    app.act(|s, window, cx| s.open_flow(window, cx));
    let file = app.read(|s, _| s.flow.file.clone());
    let Some(Err(message)) = file else {
        panic!("expected an error, got {file:?}")
    };
    assert!(
        message.contains(FILE_NAME) && message.contains("line 3"),
        "{message}"
    );
    assert!(flow_group(&mut app).is_empty());
    assert!(app.read(|s, _| matches!(s.ops.dialog, Some(Dialog::Flow))));
}

#[gpui::test]
fn create_writes_a_template_the_app_then_reads(cx: &mut TestAppContext) {
    // TEST_POINT: Create must write the template and the same session must pick it up into the Flow group.
    let repo = Repo::new("flow-create");
    let mut app = launch(cx, &repo);
    app.act(|s, window, cx| s.open_flow(window, cx));
    assert!(app.read(|s, _| matches!(s.flow.file, Some(Ok(None)))));
    app.act(|s, _, cx| s.create_flow_file(cx));
    app.wait_idle();
    let text = std::fs::read_to_string(repo.path().join(FILE_NAME)).unwrap();
    assert!(
        text.contains("release:") && text.contains("into: [main]"),
        "{text}"
    );
    assert_eq!(app.note(), Some((format!("Created {FILE_NAME}."), false)));
    assert!(app.read(|s, _| s.flow.flow().is_some()));
    assert_eq!(flow_group(&mut app)[..2], ["release", "main"]);
}

#[gpui::test]
fn propagate_previews_then_merges_and_stops_at_the_conflict(cx: &mut TestAppContext) {
    // TEST_POINT: a conflict must stop the run after the earlier steps merged and leave the conflicting target untouched.
    let repo = chain("flow-propagate");
    let c_before = repo.git(&["rev-parse", "c"]);
    let mut app = launch(cx, &repo);
    app.act(|s, window, cx| s.open_propagate("a".into(), window, cx));
    app.wait("the plan", |s| {
        s.propagate().is_some_and(|p| p.plan.is_some())
    });
    let pairs = app.read(|s, _| s.propagate().unwrap().pairs());
    assert_eq!(
        pairs,
        [
            ("a".to_string(), "b".to_string()),
            ("b".to_string(), "c".to_string())
        ]
    );
    assert_eq!(app.read(|s, _| s.propagate().unwrap().pending()), 2);

    app.act(|s, _, cx| s.run_propagate(cx));
    app.wait_idle();
    assert_eq!(repo.git(&["ls-tree", "--name-only", "b", "a.txt"]), "a.txt");
    assert_eq!(repo.git(&["rev-parse", "c"]), c_before);
    let (stop, merged) = app.read(|s, _| {
        let r = s.propagate().unwrap().report.as_ref().unwrap();
        (
            r.stopped.as_ref().map(|x| (x.from.clone(), x.to.clone())),
            r.merged.len(),
        )
    });
    assert_eq!(stop, Some(("b".to_string(), "c".to_string())));
    assert_eq!(merged, 1);
    let (text, error) = app.note().unwrap();
    assert!(
        error && text.starts_with("Merged 1 step. Stopped at b → c"),
        "{text}"
    );
}

#[gpui::test]
fn a_can_merge_into_edge_is_merged_manually_from_the_branch_menu(cx: &mut TestAppContext) {
    // TEST_POINT: can_merge_into edges only appear as a menu entry and merge exactly that one pair.
    let repo = Repo::empty("flow-manual");
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write("f.txt", "base\n");
    repo.commit("Base");
    repo.git(&["switch", "-q", "-c", "dev"]);
    repo.write("d.txt", "dev\n");
    repo.commit("Dev work");
    repo.git(&["switch", "-q", "main"]);
    repo.write(FILE_NAME, "branches:\n  dev:\n    can_merge_into: [main]\n");
    let mut app = launch(cx, &repo);
    let key = app.read(|s, _| {
        s.branch_rows
            .iter()
            .find(|r| r.leaf.as_ref().is_some_and(|l| l.name == "dev"))
            .unwrap()
            .key
            .clone()
    });
    app.act(|s, window, cx| s.open_branch_menu(&key, point(px(0.0), px(40.0)), window, cx));
    app.menu_pick(5);
    app.wait("the plan", |s| {
        s.propagate().is_some_and(|p| p.plan.is_some())
    });
    assert_eq!(
        app.read(|s, _| s.propagate().unwrap().title.clone()),
        "Merge dev into main"
    );
    app.act(|s, _, cx| s.run_propagate(cx));
    app.wait_idle();
    assert_eq!(repo.git(&["rev-list", "--count", "main..dev"]), "0");
    assert!(repo.path().join("d.txt").exists());
    assert_eq!(app.note(), Some(("Merged 1 step.".into(), false)));
}
