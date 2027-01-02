use std::sync::Arc;

use serde_json::json;

use crate::store::standing::Briefing;
use crate::thread::context::told_tasks::TaskNow;
use crate::thread::message::{Message, Outgoing};
use crate::thread::tests::support::{
    ID, ended, ended_unread, failed, heard, idle, opened_with, send, send_next,
};
use crate::thread::transcript::{Content, Speaker};
use crate::thread::{Thread, ThreadId};

const INSTRUCTIONS: &str = "<main_agent>";
const ROW: &str = "- [Exporter](thread:5): decide: Keep files?";

fn heeds(thread: &mut Thread, state: &str) {
    thread.heed_tasks(Some(vec![TaskNow {
        thread: ThreadId(5),
        title: "Exporter".to_string(),
        state: state.to_string(),
    }]));
}

fn main_thread() -> Thread {
    let mut thread = idle();
    thread.recall_briefing(true, &Arc::new(Briefing::default()));
    thread.heed_tasks(Some(Vec::new()));
    thread
}

fn working() -> Thread {
    let mut thread = main_thread();
    send(&mut thread, "go");
    heeds(&mut thread, "decide: Keep files?");
    thread
}

fn briefed() -> Thread {
    let mut thread = working();
    steer(&mut thread, "and now?", true);
    heard(&mut thread, ended("endTurn"));
    thread
}

fn steer(thread: &mut Thread, text: &str, is_taken: bool) -> Outgoing {
    let steered = thread.steer(Message::plain(text));
    let steered = steered.expect("a message that is steered");
    if is_taken {
        thread.taken(steered.id);
    }
    steered
}

fn brief_of(thread: &Thread, sent: &Outgoing) -> String {
    thread
        .brief_to_send(sent.id)
        .unwrap_or_default()
        .to_string()
}

fn brief_sent(thread: &mut Thread, text: &str) -> String {
    let id = send(thread, text);
    thread.brief_to_send(id).unwrap_or_default().to_string()
}

fn told(thread: &Thread) -> Vec<String> {
    let entries = thread.transcript().entries().iter();
    let notes = entries.filter_map(|entry| match &entry.content {
        Content::Text(text) if text.speaker == Speaker::Notes => Some(text.text.clone()),
        _ => None,
    });
    notes.collect()
}

fn rows_told(thread: &Thread) -> usize {
    told(thread)
        .iter()
        .filter(|note| note.contains(ROW))
        .count()
}

#[test]
fn a_steered_message_carries_what_is_due_once() {
    // TEST_POINT: R3 and R11, also while the first one is still on its way
    let mut thread = main_thread();
    thread.recall_briefing(false, &Arc::new(Briefing::default()));
    send(&mut thread, "go");
    thread.recall_briefing(true, &Arc::new(Briefing::default()));
    heeds(&mut thread, "decide: Keep files?");

    let first = steer(&mut thread, "and now?", false);
    let second = steer(&mut thread, "be brief", false);

    let brief = brief_of(&thread, &first);
    assert!(
        brief.contains(INSTRUCTIONS) && brief.contains(ROW),
        "{brief}"
    );
    assert_eq!(brief_of(&thread, &second), "");
    assert!(told(&thread).is_empty());
    thread.taken(first.id);
    thread.taken(second.id);
    assert_eq!(told(&thread).len(), 2);
    let third = steer(&mut thread, "one more", true);
    assert_eq!(brief_of(&thread, &third), "");
}

#[test]
fn a_compaction_makes_the_instructions_due_and_no_row() {
    // TEST_POINT: R3
    let mut thread = briefed();
    send(&mut thread, "/compact");
    let compacted =
        json!({ "event": "compacted", "data": { "id": "c-1", "automatic": false, "before": 9 } });
    heard(&mut thread, compacted);
    heard(&mut thread, ended("endTurn"));

    let brief = brief_sent(&mut thread, "go on");
    assert!(
        brief.contains(INSTRUCTIONS) && !brief.contains(ROW),
        "{brief}"
    );
}

#[test]
fn a_clear_makes_the_instructions_due_and_no_row() {
    // TEST_POINT: R3
    let mut thread = briefed();
    send(&mut thread, "/clear");
    heard(&mut thread, ended("endTurn"));

    let brief = brief_sent(&mut thread, "go on");
    assert!(
        brief.contains(INSTRUCTIONS) && !brief.contains(ROW),
        "{brief}"
    );
}

#[test]
fn a_command_carries_nothing_and_it_stays_due() {
    // TEST_POINT: R3 and R11, a command with text in front of it may be no command any more
    let mut thread = main_thread();
    heeds(&mut thread, "decide: Keep files?");
    for command in ["/compact", "/model fast"] {
        assert_eq!(brief_sent(&mut thread, command), "");
        heard(&mut thread, ended("endTurn"));
    }
    assert!(told(&thread).is_empty());
    let brief = brief_sent(&mut thread, "go");
    assert!(
        brief.contains(INSTRUCTIONS) && brief.contains(ROW),
        "{brief}"
    );
}

#[test]
fn a_row_with_a_message_that_was_not_read_goes_out_again() {
    // TEST_POINT: R11
    let mut thread = working();
    let said = json!({ "messageId": null, "text": "Given." });
    heard(&mut thread, json!({ "event": "text", "data": said }));
    let steered = steer(&mut thread, "and now?", true);
    assert_eq!(rows_told(&thread), 1);

    let unread = ended_unread("cancelled", &[steered.id.0], false);
    heard(&mut thread, unread);

    assert_eq!(rows_told(&thread), 0);
    thread.queue_mut().release();
    assert_eq!(send_next(&mut thread).as_deref(), Some("and now?"));
    let sent = thread.sent.as_ref().expect("a message on its way");
    let sent = sent.outgoing.clone();
    let brief = brief_of(&thread, &sent);
    assert!(
        brief.contains(ROW) && !brief.contains(INSTRUCTIONS),
        "{brief}"
    );
}

fn lost_and_back(is_read: bool) -> Thread {
    let mut thread = working();
    let first = thread.sent.as_ref().expect("the first message");
    let first = first.outgoing.uuid.clone();
    let steered = steer(&mut thread, "and now?", true);
    heard(&mut thread, failed(true, None));
    assert_eq!(rows_told(&thread), 0);

    assert!(thread.retry().is_some());
    let mut read = vec![first];
    read.extend(is_read.then_some(steered.uuid));
    thread.apply(opened_with(ID, "session-1", read));
    thread
}

#[test]
fn a_row_that_was_read_before_the_session_was_lost_does_not_go_out_again() {
    // TEST_POINT: R3 and R11, the note of a message that was read stays in the conversation
    let mut thread = lost_and_back(true);
    assert_eq!(rows_told(&thread), 1);
    assert_eq!(brief_sent(&mut thread, "go on"), "");

    heard(&mut thread, ended("endTurn"));
    heeds(&mut thread, "check: Done");
    let brief = brief_sent(&mut thread, "and now?");
    assert!(brief.contains("check: Done"), "{brief}");
}

#[test]
fn a_row_that_was_lost_with_the_session_goes_out_again() {
    // TEST_POINT: R11, a repeat is better than a row that is missing
    let mut thread = lost_and_back(false);
    assert_eq!(rows_told(&thread), 0);
    let brief = brief_sent(&mut thread, "go on");
    assert!(brief.contains(ROW), "{brief}");
}
