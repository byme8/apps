use std::path::PathBuf;
use std::sync::Arc;

use gpui::TestAppContext;

use super::MB;
use super::batch::{
    BATCH, assert_batch_sent_to_the_bin, batch_total, mark_batch_and_confirm, size_of,
};
use super::fake_ops::{FakeOps, Threads, executor_spawner};
use super::fixture::in_fixture;
use super::harness::launch;
use super::probe::{Shown, picked};

// TEST_POINT: the only destructive path; it must delete exactly the confirmed item, only after confirmation, and report progress and the freed size. Labels are checked for presence on screen; their numbers come from state.
#[gpui::test]
fn delete_confirms_then_reports_progress_and_freed_size(cx: &mut TestAppContext) {
    let (ops, gate) = FakeOps::gated();
    let threads = Threads::default();
    let mut app = launch(cx, ops.clone(), threads.spawner());
    app.press("down down");

    app.press("delete");
    assert_eq!(app.dialog(), Some((1, false)));
    assert_eq!(app.state(|s| s.pending_total()), 3 * MB);
    assert!(ops.deleted().is_empty());

    app.confirm_with_keyboard();
    assert_eq!(app.dialog(), None);
    gate.wait_for_call();
    app.poll();
    assert_eq!(ops.deleted(), [(in_fixture("cache.bin"), false)]);
    let start = Shown {
        bytes: 0,
        total_bytes: 3 * MB,
        done: 0,
        total: 1,
    };
    assert_eq!(app.progress(), Some(start));
    assert_eq!(app.freed(), None);
    assert!(app.names(0).contains(&"cache.bin".to_owned()));

    gate.open_one();
    threads.join();
    app.poll();
    app.settle();
    assert_eq!(app.progress(), None);
    assert_eq!(app.freed(), Some(3 * MB));
    let moved = format!(
        "Moved to Recycle Bin: {}",
        in_fixture("cache.bin").display()
    );
    assert_eq!(app.status(), moved);
    assert_eq!(app.names(0), ["media", "logs", "archive.zip", "notes.txt"]);
    assert_eq!(ops.deleted().len(), 1);
}

// TEST_POINT: the progress label is the only feedback during a long delete; it must advance once per finished item and its byte count must rise with each one, not jump at the end. The label's wording is not readable from a test; its presence is checked on screen and its numbers in state.
#[gpui::test]
fn delete_progress_steps_per_item(cx: &mut TestAppContext) {
    let (ops, gate) = FakeOps::gated();
    let threads = Threads::default();
    let mut app = launch(cx, ops.clone(), threads.spawner());
    mark_batch_and_confirm(&mut app);

    let total = batch_total();
    gate.wait_for_call();
    app.poll();
    let shown = |bytes, done| Shown {
        bytes,
        total_bytes: total,
        done,
        total: 3,
    };
    assert_eq!(app.progress(), Some(shown(0, 0)));

    let mut last = 0;
    for done in 1..=2 {
        gate.open_one();
        gate.wait_for_call();
        let paths = ops.deleted();
        let bytes: u64 = paths[..done].iter().map(|(p, _)| size_of(p)).sum();
        assert!(bytes > last, "deleted bytes must rise at step {done}");
        last = bytes;
        app.poll();
        app.settle_bar();
        assert_eq!(app.progress(), Some(shown(bytes, done)));
        assert_eq!(app.freed(), None);
    }

    gate.open_one();
    threads.join();
    app.poll();
    app.settle();
    assert_eq!(app.freed(), Some(total));
    assert_batch_sent_to_the_bin(&ops);
}

// TEST_POINT: a failed item must not count as freed space and must surface in the error count, otherwise the user believes space was reclaimed that was not.
#[gpui::test]
fn failed_items_leave_the_bar_short_and_are_reported(cx: &mut TestAppContext) {
    let failing = [in_fixture("cache.bin")];
    let ops = FakeOps::failing(&failing);
    let spawn = executor_spawner(cx);
    let mut app = launch(cx, ops.clone(), spawn);
    mark_batch_and_confirm(&mut app);

    let total = batch_total();
    let succeeded: u64 = BATCH
        .iter()
        .filter(|(name, _)| !failing.contains(&in_fixture(name)))
        .map(|(_, size)| size)
        .sum();
    assert_ne!(succeeded, total);

    app.poll();
    app.settle_bar();
    let end = Shown {
        bytes: succeeded,
        total_bytes: total,
        done: 3,
        total: 3,
    };
    assert_eq!(app.progress(), Some(end));
    app.settle();
    assert_eq!(app.freed(), Some(succeeded));
    assert_batch_sent_to_the_bin(&ops);
    assert_eq!(app.error_count(), 1);
    assert_ne!(app.status(), "3 items could not be removed");
    assert_eq!(app.names(0), ["media", "cache.bin", "logs"]);
}

// TEST_POINT: when every item fails the app must say so instead of reporting a freed size; the status text is read from state, which the status bar shows verbatim.
#[gpui::test]
fn all_failed_items_report_no_freed_size(cx: &mut TestAppContext) {
    let failing: Vec<PathBuf> = BATCH.iter().map(|(n, _)| in_fixture(n)).collect();
    let ops = FakeOps::failing(&failing);
    let spawn = executor_spawner(cx);
    let mut app = launch(cx, ops.clone(), spawn);
    mark_batch_and_confirm(&mut app);

    app.poll();
    app.settle();
    assert_eq!(app.status(), "3 items could not be removed");
    assert_batch_sent_to_the_bin(&ops);
    assert_eq!(app.error_count(), 3);
    assert_eq!(app.freed(), None);
    assert_eq!(
        app.names(0),
        ["media", "cache.bin", "logs", "archive.zip", "notes.txt"]
    );
}

// TEST_POINT: backing out of the dialog must delete nothing and hand the keyboard back to the columns.
#[gpui::test]
fn escape_cancels_the_delete(cx: &mut TestAppContext) {
    let ops = Arc::<FakeOps>::default();
    let mut app = launch(cx, ops.clone(), Threads::default().spawner());
    app.press("down down delete");
    assert_eq!(app.dialog(), Some((1, false)));

    app.press("escape");
    assert_eq!(app.dialog(), None);
    assert!(ops.deleted().is_empty());
    assert_eq!(app.selection(), picked(&["cache.bin"]));

    app.press("down");
    assert_eq!(app.selection(), picked(&["logs", ""]));
    assert!(ops.deleted().is_empty());
}
