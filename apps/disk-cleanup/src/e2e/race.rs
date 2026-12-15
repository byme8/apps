use std::collections::HashSet;
use std::time::Duration;

use gpui::TestAppContext;

use super::batch::{BATCH, assert_batch_sent_to_the_bin, mark_batch_and_confirm, size_of};
use super::fake_ops::{FakeOps, Threads};
use super::fixture::in_fixture;
use super::harness::{App, launch};
use crate::tree::NodeId;

fn race_step(app: &mut App, marks: &mut HashSet<NodeId>) {
    match app.cx.executor().rng().random_range(0..6u32) {
        0 => app.press("up"),
        1 => app.press("down"),
        2 => {
            let (cursor, root) = app.state(|s| (s.focused(), s.tree.as_ref().unwrap().root));
            if let Some(id) = cursor.filter(|&id| id != root)
                && !marks.remove(&id)
            {
                marks.insert(id);
            }
            app.press("space");
        }
        3 => {
            let busy = app.state(|s| s.busy());
            app.press("delete");
            if busy {
                assert_eq!(app.dialog(), None, "Delete while busy opened the dialog");
            } else if app.dialog().is_some() {
                app.press("escape");
            }
        }
        4 => app.poll(),
        _ => app.advance(Duration::from_millis(16)),
    }
}

// TEST_POINT: item completions, poll ticks and keystrokes interleave in a different seeded order each iteration; marks toggled mid-job must survive the prune of deleted items, a failed item must not count as freed, and Delete while busy must not open the dialog.
#[gpui::test(iterations = 50)]
fn delete_races_with_polling_and_keys(cx: &mut TestAppContext) {
    let failing = [in_fixture("archive.zip")];
    let (ops, gate) = FakeOps::gated_failing(&failing);
    let threads = Threads::default();
    let mut app = launch(cx, ops.clone(), threads.spawner());
    mark_batch_and_confirm(&mut app);
    let mut marks: HashSet<NodeId> = app.state(|s| s.marked.clone());

    for _ in BATCH {
        gate.wait_for_call();
        for _ in 0..app.cx.executor().rng().random_range(0..6usize) {
            race_step(&mut app, &mut marks);
        }
        gate.open_one();
    }
    threads.join();
    for _ in 0..app.cx.executor().rng().random_range(0..4usize) {
        race_step(&mut app, &mut marks);
    }
    app.poll();
    app.settle();

    assert_batch_sent_to_the_bin(&ops);
    let succeeded: u64 = ops
        .deleted()
        .iter()
        .filter(|(path, _)| !failing.contains(path))
        .map(|(path, _)| size_of(path))
        .sum();
    assert_eq!(app.state(|s| s.freed), succeeded);
    assert_eq!(app.freed(), Some(succeeded));
    assert_eq!(app.error_count(), 1);
    assert!(!app.state(|s| s.busy()));
    assert_eq!(app.dialog(), None);
    let alive: HashSet<NodeId> = app.state(|s| {
        let tree = s.tree.as_ref().unwrap();
        marks
            .iter()
            .copied()
            .filter(|&id| tree.is_alive(id))
            .collect()
    });
    assert_eq!(app.state(|s| s.marked.clone()), alive);
    assert_eq!(app.names(0), ["media", "logs", "archive.zip"]);
}
