use super::support::{ID, ended, failed, heard, idle, opened_with, send, send_next, working};
use crate::thread::message::Message;
use crate::thread::queue::Queue;

fn texts(thread: &crate::thread::Thread) -> Vec<String> {
    thread.queue().messages().map(|m| m.text.clone()).collect()
}

#[test]
fn queued_messages_go_out_one_per_turn_in_order() {
    // TEST_POINT: R14, three queued messages are three turns, in the order they were typed
    let mut thread = working("first");
    thread.queue_mut().push(Message::plain("second"));
    thread.queue_mut().push(Message::plain("third"));
    assert!(send_next(&mut thread).is_none());

    heard(&mut thread, ended("endTurn"));
    assert_eq!(send_next(&mut thread).as_deref(), Some("second"));
    assert!(send_next(&mut thread).is_none());

    heard(&mut thread, ended("endTurn"));
    assert_eq!(send_next(&mut thread).as_deref(), Some("third"));

    heard(&mut thread, ended("endTurn"));
    assert!(send_next(&mut thread).is_none());
    assert!(texts(&thread).is_empty());
}

#[test]
fn the_queue_is_held_after_stop_until_send_next() {
    // TEST_POINT: R16, after Stop nothing in the queue is sent until the user presses Send next
    let mut thread = working("first");
    thread.queue_mut().push(Message::plain("second"));
    assert!(thread.stop());
    heard(&mut thread, ended("cancelled"));

    assert!(thread.queue().is_held());
    assert!(send_next(&mut thread).is_none());
    assert_eq!(texts(&thread), ["second"]);

    thread.queue_mut().release();
    assert_eq!(send_next(&mut thread).as_deref(), Some("second"));
}

#[test]
fn the_queue_is_held_after_a_failure_and_after_a_turn_that_did_not_end_normally() {
    // TEST_POINT: R16, a failed or cut-short turn must not send the next message on its own
    let mut failing = working("first");
    failing.queue_mut().push(Message::plain("second"));
    heard(&mut failing, failed(false, None));
    assert!(failing.queue().is_held());
    assert!(send_next(&mut failing).is_none());

    let mut limited = working("first");
    limited.queue_mut().push(Message::plain("second"));
    heard(&mut limited, ended("maxTokens"));
    assert!(limited.queue().is_held());
    assert!(send_next(&mut limited).is_none());
}

#[test]
fn a_queue_that_comes_back_after_a_restart_is_held() {
    // TEST_POINT: R16 and R17, queued text is saved and comes back held, and opening sends nothing
    let saved = vec![Message::plain("one"), Message::plain("two")];
    let mut thread = idle();
    *thread.queue_mut() = Queue::kept(saved, Vec::new());

    assert!(thread.queue().is_held());
    assert!(send_next(&mut thread).is_none());
    assert_eq!(texts(&thread), ["one", "two"]);

    thread.queue_mut().release();
    assert_eq!(send_next(&mut thread).as_deref(), Some("one"));
}

#[test]
fn an_empty_queue_is_not_held_and_a_blank_saved_message_is_dropped() {
    // TEST_POINT: a held flag with nothing in the queue must not block the next message
    let saved = vec![Message::plain("  "), Message::plain("real")];
    let kept = Queue::kept(saved, Vec::new());

    assert_eq!(kept.messages().count(), 1);

    let mut empty = Queue::kept(Vec::new(), Vec::new());
    empty.hold();
    assert!(!empty.is_held());
}

#[test]
fn a_message_being_edited_is_saved_with_its_edited_text_and_the_original_after_escape() {
    // TEST_POINT: R11, what is typed in a queued message is saved as typed, Escape gives the original
    let mut thread = working("first");
    thread.queue_mut().push(Message::plain("original"));
    thread.queue_mut().edit(0);
    thread.queue_mut().type_edit("edited text");

    let saved: Vec<String> = thread
        .queue()
        .unsent()
        .into_iter()
        .map(|m| m.text)
        .collect();
    assert_eq!(saved, ["edited text"]);
    assert_eq!(texts(&thread), ["original"]);

    thread.queue_mut().restore();
    let saved: Vec<String> = thread
        .queue()
        .unsent()
        .into_iter()
        .map(|m| m.text)
        .collect();
    assert_eq!(saved, ["original"]);
    assert_eq!(thread.queue().editing(), None);
}

#[test]
fn an_open_edit_survives_opening_the_session_again() {
    // TEST_POINT: R11, Retry must not drop typed text, and Escape must not bring back a read message
    let steered = "the agent has read this";
    let mut thread = idle();
    let id = "steered-id".to_string();
    *thread.queue_mut() = Queue::kept(vec![Message::plain(steered)], vec![Some(id.clone())]);
    thread.queue_mut().edit(0);
    thread.queue_mut().type_edit("a better wording");
    send(&mut thread, "go");
    heard(&mut thread, failed(true, None));
    thread.retry();
    thread.apply(opened_with(ID, "session-1", vec![id]));

    assert_eq!(thread.queue().editing(), Some(0));
    assert_eq!(
        thread.queue().unsent(),
        [Message::plain("a better wording")]
    );

    thread.queue_mut().restore();
    assert!(texts(&thread).is_empty());
}

#[test]
fn keeping_an_edit_replaces_the_text_and_a_blank_edit_removes_the_message() {
    // TEST_POINT: an edited message goes out with its edited text, and emptying it removes it
    let mut thread = working("first");
    thread.queue_mut().push(Message::plain("original"));
    thread.queue_mut().edit(0);
    thread.queue_mut().keep("edited");
    assert_eq!(texts(&thread), ["edited"]);

    thread.queue_mut().edit(0);
    thread.queue_mut().keep("   ");
    assert!(texts(&thread).is_empty());
}

#[test]
fn the_message_being_edited_first_is_not_sent_under_the_user() {
    // TEST_POINT: a message that is open in its editor must not leave while the user types in it
    let mut thread = working("first");
    thread.queue_mut().push(Message::plain("editing"));
    thread.queue_mut().push(Message::plain("later"));
    thread.queue_mut().edit(0);
    heard(&mut thread, ended("endTurn"));

    assert!(send_next(&mut thread).is_none());

    thread.queue_mut().keep("editing, done");
    assert_eq!(send_next(&mut thread).as_deref(), Some("editing, done"));
}

#[test]
fn removing_a_message_before_the_one_edited_keeps_the_edit_on_its_message() {
    // TEST_POINT: the edit follows its message when another one is removed, so no text is lost
    let mut thread = working("first");
    thread.queue_mut().push(Message::plain("a"));
    thread.queue_mut().push(Message::plain("b"));
    thread.queue_mut().edit(1);
    thread.queue_mut().type_edit("b edited");

    assert_eq!(
        thread.queue_mut().remove(0).map(|m| m.text),
        Some("a".to_string())
    );
    assert_eq!(thread.queue().editing(), Some(0));

    let saved: Vec<String> = thread
        .queue()
        .unsent()
        .into_iter()
        .map(|m| m.text)
        .collect();
    assert_eq!(saved, ["b edited"]);
}

#[test]
fn a_message_sent_while_the_thread_is_idle_does_not_wait() {
    // TEST_POINT: R14, only a message sent while Working or Waiting is held back
    let mut thread = idle();
    send(&mut thread, "now");

    assert!(thread.in_turn());
    assert!(thread.queue().messages().next().is_none());
    assert!(thread.take_waiting().is_none());
}
