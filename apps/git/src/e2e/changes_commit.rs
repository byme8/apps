use gpui::TestAppContext;

use super::App;
use super::changes::{dirty, to_changes};
use super::fixture::Repo;
use super::launch;
use crate::ui::keys::chord;

fn write_message(app: &mut App, summary: &str, body: &str) {
    app.act(|s, _, cx| {
        s.changes
            .summary
            .update(cx, |f, cx| f.set_text(summary, cx));
        s.changes.body.update(cx, |f, cx| f.set_text(body, cx));
    });
}

fn can_commit(app: &mut App) -> bool {
    app.read(|s, cx| s.can_commit(cx))
}

fn last_message(repo: &Repo) -> String {
    repo.git(&["log", "-1", "--format=%B"])
}

#[gpui::test]
fn commit_button_commits_the_staged_files_with_message_and_description(cx: &mut TestAppContext) {
    // TEST_POINT: the commit button path must join summary and description with a blank line and clear the fields.
    let repo = dirty("commit-button");
    let before = repo.count(&["HEAD"]);
    let mut app = launch(cx, &repo);
    to_changes(&mut app);
    write_message(&mut app, "Edit the greeting", "Longer explanation.");
    assert!(can_commit(&mut app));
    app.act(|s, _, cx| s.commit_changes(cx));
    app.wait_idle();
    assert_eq!(repo.count(&["HEAD"]), before + 1);
    assert_eq!(
        last_message(&repo),
        "Edit the greeting\n\nLonger explanation."
    );
    assert_eq!(
        repo.git(&["show", "--name-only", "--format=", "HEAD"]),
        "greeting.txt"
    );
    assert_eq!(
        app.note(),
        Some(("Committed \"Edit the greeting\".".into(), false))
    );
    let (summary, body, staged) = app.read(|s, cx| {
        (
            s.changes.summary.read(cx).text().to_owned(),
            s.changes.body.read(cx).text().to_owned(),
            s.changes.staged_count(),
        )
    });
    assert_eq!((summary.as_str(), body.as_str(), staged), ("", "", 0));
}

#[gpui::test]
fn ctrl_enter_commits_like_the_button(cx: &mut TestAppContext) {
    // TEST_POINT: the keyboard shortcut must reach the same handler as the button while the Changes list has focus.
    let repo = dirty("commit-keys");
    let before = repo.count(&["HEAD"]);
    let mut app = launch(cx, &repo);
    to_changes(&mut app);
    write_message(&mut app, "Committed by key", "");
    app.act(|s, window, cx| s.changes.focus.focus(window, cx));
    app.press(chord!("enter"));
    app.wait_idle();
    assert_eq!(repo.count(&["HEAD"]), before + 1);
    assert_eq!(last_message(&repo), "Committed by key");
}

#[gpui::test]
fn commit_is_disabled_without_a_staged_file_or_a_message(cx: &mut TestAppContext) {
    // TEST_POINT: both the button and the shortcut call can_commit; a blank message or an empty index must create no commit.
    let repo = Repo::new("commit-disabled");
    let head = repo.git(&["rev-parse", "HEAD"]);
    repo.write("greeting.txt", "edit\n");
    let mut app = launch(cx, &repo);
    to_changes(&mut app);
    write_message(&mut app, "Message but nothing staged", "");
    assert!(!can_commit(&mut app));
    app.act(|s, _, cx| s.commit_changes(cx));

    app.act(|s, _, cx| s.stage_group(crate::ui::changes::Group::Changes, cx));
    app.wait_idle();
    write_message(&mut app, "   ", "A description alone");
    assert!(!can_commit(&mut app));
    app.act(|s, _, cx| s.commit_changes(cx));
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);

    write_message(&mut app, "Now it works", "");
    assert!(can_commit(&mut app));
    app.act(|s, _, cx| {
        s.ops.running = Some("Fetching...".into());
        assert!(!s.can_commit(cx));
        s.ops.running = None;
    });
}
