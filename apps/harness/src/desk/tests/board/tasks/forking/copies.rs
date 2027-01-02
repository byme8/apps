use serde_json::json;

use super::{DIRECTION, exporter, working};
use crate::desk::tests::board::tasks::led;
use crate::desk::tests::board::{BoardAct, READY, WORKING};
use crate::link::around::board::BoardPlace;
use crate::link::intent::Intent;
use crate::store::standing::{Standing, Task};

const PLACES: [BoardPlace; 4] = [
    BoardPlace::Ready,
    BoardPlace::NeedsYou,
    BoardPlace::Parked,
    BoardPlace::Done,
];

#[test]
fn a_card_at_rest_that_was_not_opened_is_copied_and_notices_nothing() {
    for to in PLACES {
        let (mut led, thread) = exporter();
        led.acts(BoardAct::Move { thread, to });
        let mut led = led.restart();
        let before = led.record(thread).clone();
        let place = led.app.room.card_place(thread);

        let copy = led.forks(thread, DIRECTION);
        assert_eq!(led.app.room.card_place(copy), WORKING, "{to:?}");
        let card = led.app.room.card(copy);
        assert_eq!(card.forked_from.as_deref(), Some("Exporter"));
        assert_eq!(card.title, DIRECTION);
        assert_eq!(led.app.room.open(), None, "the board stays");

        let sent = led.last_sent_to(copy);
        assert_eq!(sent.text, DIRECTION);
        for part in ["<fork>", "Investigate first", "report now speaks for it"] {
            assert!(sent.context.contains(part), "{}", sent.context);
        }
        assert!(!sent.context.contains("Only answer the message"));
        assert_eq!(led.app.told("resume", "fork"), [json!(true)]);

        assert_eq!(led.record(thread), &before);
        assert_eq!(led.app.room.card_place(thread), place);
        assert_eq!(led.agents_of(thread), 0);
        assert!(led.sent_to(thread).is_empty());
    }
}

#[test]
fn a_card_that_works_is_copied_and_works_on() {
    let (mut led, _) = exporter();
    let slow = working(&mut led, "Slow start");
    led.says(slow, "It reads all files.");
    led.goes_to_board();
    assert_eq!(led.app.room.card_place(slow), WORKING);
    let (agents, before) = (led.agents_of(slow), led.record(slow).clone());

    let copy = led.forks(slow, "Look at the disk");
    assert_eq!(led.app.room.card_place(copy), WORKING);
    let said = led.app.room.said_by(copy);
    assert!(
        said.contains(&"It reads all files.".to_string()),
        "{said:?}"
    );

    assert_eq!(led.record(slow), &before);
    assert_eq!((led.agents_of(slow), led.sent_to(slow).len()), (agents, 1));
    led.finishes(slow, "It starts at once");
    assert_eq!(led.line(slow), "It starts at once");
    assert_eq!(led.app.room.card_place(copy), WORKING);
}

#[test]
fn a_copy_stands_beside_the_original() {
    let mut led = led(2, |saved| {
        super::super::under(saved, 1, 2);
    });
    led.writes(2, "Look at the icons");
    led.ends(2);
    led.acts(BoardAct::Move {
        thread: 2,
        to: BoardPlace::Parked,
    });
    led.gives_to(2);
    led.goes_to_board();
    let copy = led.forks(2, DIRECTION);
    let (original, copied) = (led.record(2), led.record(copy));
    assert!(original.parent.is_some());
    assert_eq!(
        (copied.parent, copied.group),
        (original.parent, original.group)
    );
}

#[test]
fn a_thread_that_is_no_task_becomes_one_as_a_copy() {
    let mut led = led(1, |_| {});
    led.writes(1, "Look at the icons");
    led.ends(1);
    led.goes_to_board();
    let copy = led.forks(1, DIRECTION);
    assert!(led.record(1).task.is_none());
    assert!(led.record(copy).task.is_some());
    let (original, copied) = (led.record(1), led.record(copy));
    assert_eq!(copied.parent, original.parent);
    assert_eq!(copied.group, original.group);
}

#[test]
fn a_copy_waits_for_nothing_and_a_waiting_card_has_no_fork() {
    let (mut led, exporter) = exporter();
    let notes = led.waits_for(&[exporter]);
    led.goes_to_board();
    led.acts(BoardAct::Fork { thread: notes });
    assert!(led.shown_box().is_none());

    led.is_done(exporter);
    led.finishes(notes, "Written");
    let copy = led.forks(notes, DIRECTION);
    let task = led.record(copy).task.clone().expect("a task");
    assert!(task.after.is_empty());
    assert_eq!(led.record(copy).standing, Standing::Working);
}

#[test]
fn a_copy_reports_for_itself() {
    let (mut led, exporter) = exporter();
    let before = led.record(exporter).clone();
    let copy = led.forks(exporter, DIRECTION);
    led.finishes(copy, "It works without a new format");
    assert_eq!(led.line(copy), "It works without a new format");
    assert_eq!(led.record(exporter), &before);
}

#[test]
fn a_copy_of_a_copy_names_its_own_original_also_after_that_is_removed() {
    let (mut led, exporter) = exporter();
    let first = led.forks(exporter, "First way");
    led.finishes(first, "Tried");
    let second = led.forks(first, "Second way");
    led.finishes(second, "Tried too");
    let origin = |led: &mut super::Led| led.app.room.card(second).forked_from;
    assert_eq!(origin(&mut led).as_deref(), Some("First way"));

    led.app.does(Intent::Remove { thread: first });
    assert!(led.app.room.record(first).is_none());
    assert_eq!(origin(&mut led).as_deref(), Some("First way"));
    let mut led = led.restart();
    assert_eq!(origin(&mut led).as_deref(), Some("First way"));
    let third = led.forks(second, "Third way");
    let card = led.app.room.card(third);
    assert_eq!(card.forked_from.as_deref(), Some("Second way"));
}

#[test]
fn the_main_agent_is_told_of_a_copy_by_the_present_title() {
    let (mut led, exporter) = exporter();
    let copy = led.forks(exporter, DIRECTION);
    led.finishes(copy, "Tried");
    let title = Some("Large files".to_string());
    let store = &mut led.app.room.desk.store;
    store.edit(crate::thread::ThreadId(exporter), |record| {
        record.title = title
    });
    led.ends(led.main);
    led.writes(led.main, "And now?");
    let told = led.last_sent_to(led.main).context;
    assert!(
        told.contains("forked from \u{201C}Large files\u{201D}"),
        "{told}"
    );
}

#[test]
fn a_stored_task_keeps_the_title_of_the_one_it_names() {
    let mut task = Task::default();
    assert!(!task.names(crate::thread::ThreadId(1)));
    task.keep_title(crate::thread::ThreadId(1), "Exporter");
    assert_eq!(task, Task::default());
    let _ = READY;
}
