use serde_json::{Value, json};

use super::{Led, led, text_of};
use crate::desk::tests::board::{
    BoardAct, BoardLabel, PARKED, READY, WORKING, needs_you, standing::own_turn,
};
use crate::desk::timers::Purpose;
use crate::link::intent::Intent;
use crate::store::standing::PlacedBy;
use crate::thread::ThreadId;

const TASK: u64 = 1;
const LONGEST_LIST: usize = 30_000;

fn task() -> Led {
    let mut led = led(1, |_| {});
    led.gives_to(TASK);
    led
}

fn builds(led: &mut Led, state: &str) {
    let build = json!({
        "id": "build", "kind": "command", "name": "Build", "command": "make",
        "agent": null, "state": state, "started": 1, "ended": null, "until": null,
    });
    led.app.update(
        TASK,
        json!({ "event": "tasks", "data": { "list": [build] } }),
    );
}

fn goes_by_itself(led: &mut Led, how: &str) {
    let told: Value = own_turn(how);
    led.app.update(TASK, told);
}

fn time_is_up(led: &mut Led) {
    led.app.room.desk.on_time(Purpose::Kept(ThreadId(TASK)));
    led.app.settle();
}

#[test]
fn each_label_places_the_card_when_the_turn_ends_and_the_line_shows_at_once() {
    // TEST_POINT: R6, and such a turn is not sorted
    let places = [
        ("ready", READY),
        ("decide", needs_you(BoardLabel::Decide)),
        ("check", needs_you(BoardLabel::Check)),
        ("parked", PARKED),
    ];
    for (label, place) in places {
        let mut led = task();
        let answer = led.reports(TASK, label, "Keep\n  files?");
        assert_eq!(answer["failed"], json!(false), "{answer}");
        assert_eq!(led.app.room.card_place(TASK), WORKING, "{label}");
        assert_eq!(led.app.room.card(TASK).line, "Keep files?");
        led.ends(TASK);
        assert_eq!(led.app.room.card_place(TASK), place, "{label}");
        assert_eq!(led.app.room.card(TASK).line, "Keep files?");
        assert_eq!(led.record(TASK).placing.placed_by, Some(PlacedBy::Agent));
    }
}

#[test]
fn the_last_report_counts_and_only_for_its_own_turn() {
    let mut led = task();
    led.reports(TASK, "check", "One");
    led.reports(TASK, "decide", "Two");
    led.ends(TASK);
    assert_eq!(led.app.room.card_place(TASK), needs_you(BoardLabel::Decide));
    assert_eq!(led.app.room.card(TASK).line, "Two");

    led.writes(TASK, "Yes");
    assert_eq!(led.app.room.card(TASK).line, "");
    led.answers(TASK, "I did it.");
    assert_eq!(led.app.room.card_place(TASK), needs_you(BoardLabel::Reply));
}

#[test]
fn a_stopped_turn_is_stopped_whatever_it_reported() {
    // TEST_POINT: R7
    let mut led = task();
    led.reports(TASK, "check", "Done");
    led.app.does(Intent::Open { thread: TASK });
    led.app.does(Intent::Stop { thread: TASK });
    let cancelled = json!({ "event": "turnEnded", "data": { "reason": "cancelled" } });
    led.app.update(TASK, cancelled);
    assert_eq!(
        led.app.room.card_place(TASK),
        needs_you(BoardLabel::Stopped)
    );
}

#[test]
fn a_report_needs_a_line_and_a_turn_and_is_cut() {
    let mut led = task();
    let blank = led.reports(TASK, "check", " \n ");
    assert!(text_of(&blank).contains("The line is empty"), "{blank}");
    led.reports(TASK, "check", &"long ".repeat(60));
    assert!(led.record(TASK).line.chars().count() <= 120);
    led.ends(TASK);
    let late = led.reports(TASK, "ready", "Late");
    assert!(text_of(&late).contains("No turn is running"), "{late}");
    assert_eq!(led.app.room.card_place(TASK), needs_you(BoardLabel::Check));
}

#[test]
fn a_build_in_the_background_keeps_a_card_that_says_so_in_working() {
    // TEST_POINT: R8, and the report of the turn that the agent starts by itself counts
    let mut led = task();
    builds(&mut led, "working");
    led.reports(TASK, "working", "The build runs");
    led.answers(TASK, "I wait.");
    assert_eq!(led.app.room.card_place(TASK), WORKING);
    time_is_up(&mut led);
    assert_eq!(led.app.room.card_place(TASK), WORKING);

    builds(&mut led, "done");
    assert_eq!(led.app.room.card_place(TASK), WORKING);
    goes_by_itself(&mut led, "began");
    led.reports(TASK, "check", "The build is done");
    goes_by_itself(&mut led, "ended");
    time_is_up(&mut led);
    assert_eq!(led.app.room.card_place(TASK), needs_you(BoardLabel::Check));
    assert_eq!(led.app.room.card(TASK).line, "The build is done");
}

#[test]
fn a_build_that_ends_without_a_word_of_the_agent_gives_a_reply() {
    // TEST_POINT: R8
    let mut led = task();
    builds(&mut led, "working");
    led.reports(TASK, "working", "The build runs");
    led.answers(TASK, "I wait.");
    builds(&mut led, "done");
    time_is_up(&mut led);
    assert_eq!(led.app.room.card_place(TASK), needs_you(BoardLabel::Reply));
    assert_eq!(led.app.room.card(TASK).line, "I wait.");
}

#[test]
fn a_build_without_a_report_does_not_hold_the_card() {
    // TEST_POINT: R8
    let mut led = task();
    builds(&mut led, "working");
    led.answers(TASK, "The server runs.");
    assert_eq!(led.app.room.card_place(TASK), needs_you(BoardLabel::Reply));
}

#[test]
fn stop_thread_ends_the_wait_for_a_build() {
    let mut led = task();
    builds(&mut led, "working");
    led.reports(TASK, "working", "The build runs");
    led.answers(TASK, "I wait.");
    let stop = json!({ "kind": "stopThread", "thread": TASK });
    let stopped = led.app.call_by(led.main, &stop);
    assert_eq!(stopped["failed"], json!(false), "{stopped}");
    assert_eq!(
        led.app.room.card_place(TASK),
        needs_you(BoardLabel::Stopped)
    );
}

#[test]
fn a_task_reports_with_the_mode_off_and_after_a_restart() {
    // TEST_POINT: R29
    let mut led = task();
    led.app.room.at_board(BoardAct::Switch { is_on: false });
    led.reports(TASK, "decide", "Which?");
    led.ends(TASK);
    let mut led = led.restart();
    led.app.room.at_board(BoardAct::Switch { is_on: true });
    assert_eq!(led.app.room.card_place(TASK), needs_you(BoardLabel::Decide));
    led.writes(TASK, "The first");
    led.reports(TASK, "check", "Done");
    led.ends(TASK);
    assert_eq!(led.app.room.card_place(TASK), needs_you(BoardLabel::Check));
}

#[test]
fn list_threads_names_the_label_the_line_and_the_main_thread_within_its_limit() {
    // TEST_POINT: R12
    let mut led = led(200, |saved| {
        for record in &mut saved.threads {
            record.line = "l".repeat(120);
        }
    });
    led.gives_to(TASK);
    led.reports(TASK, "decide", "Which?");
    led.ends(TASK);
    let list = led.app.call_by(led.main, &json!({ "kind": "listThreads" }));
    let text = text_of(&list);
    assert!(text.chars().count() <= LONGEST_LIST);
    assert!(text.contains("the main thread of Apparatus"), "{text}");
    assert!(text.contains("Needs you, Decide: “Which?”."), "{text}");
    assert!(text.contains("Go on with from"), "{text}");
}
