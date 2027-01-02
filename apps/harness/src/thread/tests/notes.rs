mod briefing;

use super::support::{ID, ended_unread, failed, heard, idle, opened, send, send_next};
use crate::store::record::{GroupId, GroupRecord, NotesSeen};
use crate::thread::Thread;
use crate::thread::message::{Message, MessageId};
use crate::thread::opening::held::Sent;
use crate::thread::transcript::{Content, Speaker};

const GROUP: GroupId = GroupId(5);

fn seen(revision: u64) -> Option<NotesSeen> {
    Some(NotesSeen {
        group: GROUP,
        revision,
    })
}

fn heeds(thread: &mut Thread, notes: &str, revision: u64) {
    thread.heed_notes(Some(&GroupRecord {
        id: GROUP,
        name: "Release".to_string(),
        collapsed: false,
        notes: notes.to_string(),
        revision,
        notes_by: None,
    }));
}

fn working_with_new_notes() -> Thread {
    let mut thread = idle();
    heeds(&mut thread, "first notes", 1);
    send(&mut thread, "go");
    assert_eq!(thread.notes_seen(), seen(1));
    heeds(&mut thread, "second notes", 2);
    thread
}

fn steer(thread: &mut Thread, text: &str) -> MessageId {
    let steered = thread.steer(Message::plain(text));
    steered.expect("a message that is steered").id
}

fn told(thread: &Thread) -> Vec<String> {
    let entries = thread.transcript().entries().iter();
    let notes = entries.filter_map(|entry| match &entry.content {
        Content::Text(text) if text.speaker == Speaker::Notes => Some(text.text.clone()),
        _ => None,
    });
    notes.collect()
}

#[test]
fn a_steered_message_carries_the_notes_that_changed_in_the_turn_once() {
    // TEST_POINT: R20, "again with the next message after they changed" holds in a running turn too
    let mut thread = working_with_new_notes();

    let first = steer(&mut thread, "follow the new notes");
    let second = steer(&mut thread, "and be brief");

    let sent = thread.notes_to_send(first).expect("notes with the message");
    assert!(sent.contains("second notes"));
    assert_eq!(thread.notes_to_send(second), None);
    assert_eq!(thread.notes_seen(), seen(1));
    thread.taken(first);
    thread.taken(second);
    assert_eq!(thread.notes_seen(), seen(2));
    assert_eq!(told(&thread).len(), 2);
    let third = steer(&mut thread, "one more");
    assert_eq!(thread.notes_to_send(third), None);
}

#[test]
fn a_steered_message_tells_that_the_notes_no_longer_count() {
    // TEST_POINT: R20, a thread that leaves its group in a turn must not go on by the old notes
    let mut thread = working_with_new_notes();
    thread.heed_notes(None);

    let id = steer(&mut thread, "go on");

    let sent = thread.notes_to_send(id).expect("a word on the notes");
    assert!(sent.contains("no longer has group notes"));
    thread.taken(id);
    assert_eq!(thread.notes_seen(), None);
}

#[test]
fn notes_with_a_steered_message_the_agent_did_not_read_go_out_again() {
    // TEST_POINT: notes that came back with their message must not count as known
    let mut thread = working_with_new_notes();
    let id = steer(&mut thread, "follow the new notes");
    thread.taken(id);

    heard(&mut thread, ended_unread("cancelled", &[id.0], false));

    assert_eq!(thread.notes_seen(), seen(1));
    assert_eq!(told(&thread).len(), 1);
    thread.queue_mut().release();
    assert_eq!(
        send_next(&mut thread).as_deref(),
        Some("follow the new notes")
    );
    let sent = thread.sent.as_ref().expect("a message on its way");
    let sent = thread.notes_to_send(sent.outgoing.id).expect("the notes");
    assert!(sent.contains("second notes"));
}

#[test]
fn notes_with_a_steered_message_go_out_again_when_the_session_ends() {
    // TEST_POINT: a session that broke off may have lost the notes, so they are not taken as known
    let mut thread = working_with_new_notes();
    let id = steer(&mut thread, "follow the new notes");
    thread.taken(id);

    heard(&mut thread, failed(true, None));

    assert_ne!(thread.notes_seen(), seen(2));
    assert_eq!(told(&thread).len(), 1);
}

#[test]
fn a_thread_that_broke_off_and_left_its_group_is_still_told_so() {
    // TEST_POINT: what the agent read before the crash is unknown, so old notes must be called off
    let mut thread = working_with_new_notes();
    thread.heed_notes(None);
    let id = steer(&mut thread, "go on");
    thread.taken(id);
    heard(&mut thread, failed(true, None));
    assert!(thread.retry().is_some());
    thread.apply(opened(ID, "session-1"));

    let Some(Sent::Now(next)) = thread.send(Message::plain("and now?")) else {
        panic!("the next message was not sent");
    };

    let sent = thread.notes_to_send(next.id).expect("a word on the notes");
    assert!(sent.contains("no longer has group notes"));
}

#[test]
fn a_steered_command_goes_out_without_notes() {
    // TEST_POINT: a command with text in front of it may be no command any more
    let mut thread = working_with_new_notes();

    for command in ["/clear", "/compact"] {
        let id = steer(&mut thread, command);
        assert_eq!(thread.notes_to_send(id), None);
    }
}

#[test]
fn a_message_steered_behind_a_clear_carries_the_notes() {
    // TEST_POINT: the cleared conversation knows no notes, also those that were known before
    let mut thread = idle();
    heeds(&mut thread, "first notes", 1);
    send(&mut thread, "go");
    let clear = steer(&mut thread, "/clear");
    thread.taken(clear);

    let id = steer(&mut thread, "go on");

    let sent = thread.notes_to_send(id).expect("the notes");
    assert!(sent.contains("first notes"));
}

#[test]
fn older_notes_on_their_way_do_not_hide_what_the_agent_wrote() {
    // TEST_POINT: a steered message with older notes is read last, so the newer ones follow it
    let mut thread = working_with_new_notes();
    let older = steer(&mut thread, "follow the new notes");
    thread.taken(older);
    heeds(&mut thread, "third notes", 3);

    thread.wrote_notes(seen(3));

    let id = steer(&mut thread, "go on");
    let sent = thread.notes_to_send(id).expect("the notes");
    assert!(sent.contains("third notes"));
}
