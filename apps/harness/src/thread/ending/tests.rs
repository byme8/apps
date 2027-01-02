use super::{Course, End};
use crate::thread::Thread;
use crate::thread::tests::support::{ended, failed, heard, idle, send, working};

fn says(thread: &mut Thread, text: &str) {
    let data = serde_json::json!({ "messageId": "said", "text": text });
    heard(thread, serde_json::json!({ "event": "text", "data": data }));
}

fn ends_with(reason: &str) -> Course {
    let mut thread = working("go");
    says(&mut thread, "\n## **Found** `it`\nmore");
    heard(&mut thread, ended(reason));
    thread.turned().course.clone()
}

#[test]
fn a_turn_gives_the_first_line_of_the_answer_or_why_it_stopped() {
    // TEST_POINT: R7
    let reply = Course::Ended(End::Replied("Found it".to_string()));
    assert_eq!(ends_with("endTurn"), reply);
    for reason in ["cancelled", "maxTokens", "refusal"] {
        let course = ends_with(reason);
        let Course::Ended(End::Stopped(why)) = course else {
            panic!("{reason}: {course:?}");
        };
        assert!(!why.is_empty(), "{reason}");
    }
}

#[test]
fn a_turn_that_fails_is_failed_and_a_failure_at_rest_is_nothing() {
    let mut thread = working("go");
    heard(&mut thread, failed(false, None));
    assert_eq!(thread.turned().course, Course::Ended(End::Failed(None)));

    let mut thread = idle();
    heard(&mut thread, failed(true, None));
    assert_eq!(thread.turned().course, Course::Rests);
}

#[test]
fn a_command_that_starts_no_turn_changes_nothing_but_clear_ends_what_was_said() {
    // TEST_POINT: R7
    let mut thread = idle();
    send(&mut thread, "/compact");
    heard(&mut thread, ended("endTurn"));
    assert_eq!(thread.turned().course, Course::Rests);

    send(&mut thread, "/clear");
    assert_eq!(thread.turned().course, Course::Rests);
    heard(&mut thread, ended("endTurn"));
    assert_eq!(thread.turned().course, Course::Ended(End::Cleared));

    send(&mut thread, "/review the last change");
    says(&mut thread, "Looks good");
    assert_eq!(thread.turned().course, Course::Goes);
}

#[test]
fn a_message_that_starts_with_a_path_is_a_turn_at_once() {
    // TEST_POINT: review finding, such a turn kept the old line and standing
    let mut thread = idle();
    send(&mut thread, "/Users/me/app.log shows an error, why?");
    assert_eq!(thread.turned().course, Course::Goes);
    heard(&mut thread, ended("endTurn"));
    let course = thread.turned().course.clone();
    assert!(
        matches!(course, Course::Ended(End::Stopped(_))),
        "{course:?}"
    );
}
