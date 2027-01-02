use serde_json::json;

use super::{BoardAct, Led, led};
use crate::desk::around::switching::Switch;
use crate::desk::talk::Fate;
use crate::thread::ThreadId;

const TASK: u64 = 1;
const INSTRUCTIONS: &str = "<main_agent>";
const ROWS: &str = "<board_changes>";

fn decided() -> Led {
    let mut led = led(2, |_| {});
    led.gives_to(TASK);
    led.reports(TASK, "decide", "Keep files?");
    led.ends(TASK);
    led.answers(led.main, "Given.");
    led
}

fn told_next(led: &mut Led) -> String {
    led.writes(led.main, "And now?");
    let told = led.last_sent_to(led.main).context;
    led.answers(led.main, "Well.");
    told
}

#[test]
fn the_instructions_go_out_once_and_a_change_is_one_row() {
    // TEST_POINT: R3 and R11
    let mut led = decided();
    let first = led.sent_to(led.main).remove(0).context;
    assert!(first.contains(INSTRUCTIONS) && !first.contains(ROWS));

    let told = told_next(&mut led);
    assert!(!told.contains(INSTRUCTIONS));
    assert!(
        told.contains("- [Thread 1](thread:1): decide: Keep files?"),
        "{told}"
    );
    assert!(!told.contains("thread:2"), "{told}");
    assert_eq!(told_next(&mut led), "");

    for line in ["Half", "All"] {
        led.writes(TASK, "Yes");
        led.reports(TASK, "check", line);
        led.ends(TASK);
    }
    let told = told_next(&mut led);
    assert!(
        told.contains("check: All") && !told.contains("Half"),
        "{told}"
    );
}

#[test]
fn what_the_agent_refused_goes_out_again() {
    // TEST_POINT: R11, a refused message takes its row with it
    let mut led = decided();
    led.writes(led.main, "And now?");
    assert!(led.last_sent_to(led.main).context.contains("Keep files?"));
    let refused = json!({ "event": "turnEnded", "data": { "reason": "refusal" } });
    led.app.update(led.main, refused);

    let told = told_next(&mut led);
    assert!(
        told.contains(INSTRUCTIONS) && told.contains("Keep files?"),
        "{told}"
    );
    assert_eq!(told_next(&mut led), "");
}

#[test]
fn what_was_told_is_known_after_a_restart_and_a_change_in_between_is_due() {
    // TEST_POINT: R3 and R11
    let mut led = decided();
    told_next(&mut led);
    let mut led = led.restart();
    assert_eq!(told_next(&mut led), "");

    let mut led = decided();
    led.app.room.at_board(BoardAct::Move {
        thread: TASK,
        to: crate::link::around::board::BoardPlace::Done,
    });
    let mut led = led.restart();
    let told = told_next(&mut led);
    assert!(
        !told.contains(INSTRUCTIONS) && told.contains("done: Keep files?"),
        "{told}"
    );
}

#[test]
fn a_settled_task_and_a_removed_one_are_told_once() {
    // TEST_POINT: R11
    let mut led = decided();
    told_next(&mut led);
    led.app
        .room
        .desk
        .regroup(|saved| saved.threads[0].aside = true);
    let told = told_next(&mut led);
    assert!(told.contains("(thread:1): settled"), "{told}");

    led.app.room.desk.store.change(|saved| {
        saved.threads.retain(|record| record.id != ThreadId(TASK));
    });
    let told = told_next(&mut led);
    assert!(told.contains("“Thread 1” (1): removed"), "{told}");
    assert_eq!(told_next(&mut led), "");
}

#[test]
fn with_the_mode_off_no_row_is_sent() {
    // TEST_POINT: R11
    let mut led = led(2, |_| {});
    led.gives_to(TASK);
    led.reports(TASK, "decide", "Keep files?");
    led.ends(TASK);
    led.writes(led.main, "And now?");
    assert_eq!(led.sent_to(led.main).len(), 1);

    led.app.room.at_board(BoardAct::Switch { is_on: false });
    led.app.settle();
    led.answers(led.main, "Given.");
    let sent = led.last_sent_to(led.main);
    assert_eq!((&*sent.text, &*sent.context), ("And now?", ""));
    led.answers(led.main, "Well.");
    assert!(!led.app.room.desk.store.saved().apparatus.is_on);

    assert!(told_next(&mut led).contains("Keep files?"));
}

#[test]
fn another_main_agent_gets_the_instructions_and_no_row_that_was_read() {
    // TEST_POINT: R3
    let mut led = decided();
    told_next(&mut led);
    let switch = Switch::new(ThreadId(led.main), "able", None);
    led.app.room.desk.hand_over(&switch);
    led.app.settle();
    let told = told_next(&mut led);
    assert!(
        told.contains(INSTRUCTIONS) && !told.contains(ROWS),
        "{told}"
    );
    assert_eq!(told_next(&mut led), "");
}

#[test]
fn a_task_that_was_not_read_is_still_one_after_a_restart() {
    // TEST_POINT: R5, the wish is kept with the message
    let mut led = led(1, |_| {});
    led.writes(TASK, "go");
    led.app.hand.holds_prompts = true;
    let given = led.gives(json!({ "thread": TASK, "how": "do" }));
    assert_eq!(given["failed"], json!(false), "{given}");

    let mut led = led.restart();
    led.app
        .does(crate::link::intent::Intent::Open { thread: TASK });
    led.app.room.desk.with_thread(ThreadId(TASK), |talk| {
        talk.thread.queue_mut().release();
        talk.go_on_with_queue(Fate::Starts);
    });
    led.app.settle();
    let sent = led.last_sent_to(TASK).text;
    assert!(sent.starts_with("<apparatus_task>"), "{sent}");
    assert!(sent.contains("Do the work that is asked for."), "{sent}");
}
