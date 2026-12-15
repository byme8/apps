use gpui::{ListOffset, TestAppContext, px};

use super::fixture::Repo;
use super::{App, launch};
use crate::git::history::Kind;
use crate::git::history_restore::Target;
use crate::ui::changes::LeftMode;
use crate::ui::history_rows::HistoryRow;
use crate::ui::shell::Shell;

fn steps(s: &Shell) -> usize {
    s.open_history().map_or(0, |h| h.steps.len())
}

fn start(cx: &mut TestAppContext, repo: &Repo) -> App {
    let mut app = launch(cx, repo);
    app.act(|s, window, cx| s.set_left_mode(LeftMode::History, window, cx));
    app.wait("the history to start", |s| s.open_history().is_some());
    app
}

fn save(app: &mut App, repo: &Repo, path: &str, text: &str) {
    let before = app.read(|s, _| steps(s));
    repo.write(path, text);
    app.act(|s, _, cx| s.load_meta(cx));
    app.wait("the edit to be recorded", |s| steps(s) > before);
}

fn note(app: &mut App) -> String {
    app.read(|s, _| s.ops.note.clone().map_or(String::new(), |n| n.0))
}

#[gpui::test]
fn one_files_steps_can_be_listed_and_reset_forgets_them(cx: &mut TestAppContext) {
    // TEST_POINT: the per-file view must hide other files' steps, and Reset must never touch a file.
    let repo = Repo::new("history-filter");
    let mut app = start(cx, &repo);
    save(&mut app, &repo, "greeting.txt", "one\n");
    save(&mut app, &repo, "config.json", "{}\n");
    save(&mut app, &repo, "greeting.txt", "two\n");
    app.act(|s, window, cx| s.show_file_history("greeting.txt".into(), window, cx));
    let versions = |s: &Shell| {
        let version = |r: &&HistoryRow| matches!(r, HistoryRow::Version { .. });
        s.history.rows.iter().filter(version).count()
    };
    assert_eq!(app.read(|s, _| versions(s)), 2);

    let root = repo.path().to_path_buf();
    app.act(|s, window, cx| s.reset_history(&root, window, cx));
    app.wait("the new start", |s| s.open_history().is_some());
    assert_eq!(
        app.read(|s, _| (steps(s), s.history.filter.clone())),
        (0, None)
    );
    let text = std::fs::read_to_string(repo.path().join("greeting.txt")).unwrap();
    assert_eq!(text, "two\n");
}

#[gpui::test]
fn a_restore_is_a_step_and_a_switch_behind_the_dialog_stops_it(cx: &mut TestAppContext) {
    // TEST_POINT: the user confirmed a list of files on one branch; writing it on another would damage that branch's work.
    let repo = Repo::new("history-restore");
    let read = |path: &str| std::fs::read_to_string(repo.path().join(path)).unwrap();
    let mut app = start(cx, &repo);
    save(&mut app, &repo, "README.md", "one\n");
    save(&mut app, &repo, "README.md", "two\n");
    let first = app.read(|s, _| s.open_history().unwrap().steps[0].id);
    app.act(|s, window, cx| s.ask_restore(Target::Step(first), window, cx));
    app.act(|s, window, cx| s.restore(window, cx));
    app.wait("the restore to be recorded", |s| {
        let last = s.open_history().and_then(|h| h.steps.last());
        !s.busy() && last.is_some_and(|l| l.kind == Kind::Restore)
    });
    assert_eq!(read("README.md"), "one\n");

    let second = app.read(|s, _| s.open_history().unwrap().steps[1].id);
    app.act(|s, window, cx| s.ask_restore(Target::Step(second), window, cx));
    repo.git(&["switch", "-q", "-c", "elsewhere"]);
    app.act(|s, window, cx| s.restore(window, cx));
    app.wait("the refusal", |s| !s.busy() && s.ops.note.is_some());
    assert!(
        note(&mut app).starts_with("Nothing was restored"),
        "{}",
        note(&mut app)
    );
    assert_eq!(read("README.md"), "one\n");
}

#[gpui::test]
fn while_git_holds_its_lock_one_retry_waits_and_then_records(cx: &mut TestAppContext) {
    // TEST_POINT: reading the files in the middle of a git command records a state that never existed.
    let repo = Repo::new("history-lock");
    let mut app = start(cx, &repo);
    let lock = repo.path().join(".git/index.lock");
    std::fs::write(&lock, "").unwrap();
    repo.write("greeting.txt", "during\n");
    app.act(|s, _, cx| s.load_meta(cx));
    let root = repo.path().to_path_buf();
    app.wait("a retry to wait", |s| {
        s.history.of(&root).is_some_and(|e| e.later.is_some())
    });
    assert_eq!(app.read(|s, _| steps(s)), 0);
    std::fs::remove_file(&lock).unwrap();
    app.wait("the edit to be recorded", |s| steps(s) == 1);
    assert!(app.read(|s, _| s.history.of(&root).unwrap().later.is_none()));
}

#[gpui::test]
fn a_change_on_disk_leaves_scrolled_lists_where_they_were(cx: &mut TestAppContext) {
    // TEST_POINT: every save used to throw the lists back to the top while the user was reading further down.
    let repo = Repo::new("history-scroll");
    let mut app = start(cx, &repo);
    for i in 0..60 {
        repo.write(&format!("many/{i:02}.txt"), "x\n");
    }
    save(&mut app, &repo, "greeting.txt", "many\n");
    let step = app.read(|s, _| s.open_history().unwrap().steps[0].id);
    app.act(|s, _, cx| s.set_step_open(step, true, cx));
    let offset = ListOffset {
        item_ix: 20,
        offset_in_item: px(0.),
    };
    let top = |s: &Shell| {
        let at = s.history.list.logical_scroll_top().item_ix;
        s.history.rows[at].key()
    };
    app.act(|s, _, _| s.history.list.scroll_to(offset));
    let row = app.read(|s, _| top(s));
    save(&mut app, &repo, "greeting.txt", "more\n");
    assert_eq!(app.read(|s, _| top(s)), row);

    app.act(|s, window, cx| s.set_left_mode(LeftMode::Changes, window, cx));
    let down = ListOffset {
        item_ix: 20,
        offset_in_item: px(4.),
    };
    app.act(|s, _, _| s.changes.list.scroll_to(down));
    save(&mut app, &repo, "greeting.txt", "and more\n");
    let at = app.read(|s, _| s.changes.list.logical_scroll_top());
    assert_eq!((at.item_ix, at.offset_in_item), (20, px(4.)));
}
