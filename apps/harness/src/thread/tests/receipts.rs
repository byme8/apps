use serde_json::json;

use super::support::{ended_unread, heard, places, working};
use crate::link::change::{Receipt, Row};
use crate::link::shown::{Beside, row};
use crate::thread::Thread;
use crate::thread::message::Message;

fn receipts(thread: &Thread) -> Vec<Option<Receipt>> {
    let rows = thread.transcript().entries().iter();
    let rows = rows.map(|entry| row(&entry.content, Beside::default()));
    rows.filter_map(|row| match row {
        Row::Text { receipt, .. } => Some(receipt),
        _ => None,
    })
    .collect()
}

fn steered(thread: &mut Thread, text: &str) -> u64 {
    let id = thread.steer(Message::plain(text)).expect("a message").id;
    thread.taken(id);
    id.0
}

#[test]
fn a_steered_message_is_delivered_once_the_agent_read_it() {
    // TEST_POINT: that the server took a steered message is not yet that the agent has it
    let mut thread = working("go");
    let id = steered(&mut thread, "be brief");
    assert_eq!(receipts(&thread), [None, Some(Receipt::Waiting)]);

    let before = thread.transcript().changes().revision();
    heard(
        &mut thread,
        json!({ "event": "read", "data": { "message": id } }),
    );
    assert_eq!(receipts(&thread), [None, Some(Receipt::Delivered)]);
    assert!(thread.transcript().changes().since(before).is_some());

    heard(&mut thread, ended_unread("endTurn", &[], false));
    assert_eq!(receipts(&thread), [None, Some(Receipt::Delivered)]);
}

#[test]
fn a_message_read_as_the_turn_was_stopped_still_goes_back_to_the_queue() {
    // TEST_POINT: R16, what the end of the turn names as unread is not lost
    let mut thread = working("go");
    let id = steered(&mut thread, "be brief");
    heard(
        &mut thread,
        json!({ "event": "read", "data": { "message": id } }),
    );
    assert!(thread.stop());

    heard(&mut thread, ended_unread("cancelled", &[id], false));
    assert_eq!(places(&thread, "be brief"), (0, 1));
}
