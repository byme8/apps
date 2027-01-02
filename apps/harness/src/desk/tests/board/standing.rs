use serde_json::json;

use super::{BoardAct, BoardLabel, DONE, READY, Room, WORKING, needs_you};
use crate::desk::tests::support::{asks_permission, ended, said};
use crate::link::around::board::BoardPlace;
use crate::link::intent::Intent;

const TO_DONE: BoardAct = BoardAct::Move {
    thread: 1,
    to: BoardPlace::Done,
};

pub fn own_turn(how: &str) -> serde_json::Value {
    let mut data = json!({ "how": how });
    if how == "ended" {
        data["reason"] = json!("endTurn");
    }
    json!({ "event": "ownTurn", "data": data })
}

fn behind(working: bool) -> serde_json::Value {
    json!({ "event": "background", "data": { "working": working } })
}

fn at_work() -> Room {
    let mut room = Room::with_board(2, None);
    room.goes_to(1);
    room.starts_turn("go");
    room
}

fn replied_unseen() -> Room {
    let mut room = at_work();
    room.at_board(BoardAct::ShowBoard);
    room.hears(1, said("Found it.\nMore"));
    room.hears(1, ended());
    room
}

#[test]
fn a_reply_needs_you_also_when_it_was_read() {
    // TEST_POINT: R7 and R9
    let mut room = at_work();
    assert_eq!(room.card_place(1), WORKING);
    room.at_board(BoardAct::ShowBoard);
    room.hears(1, said("Found it.\nMore"));
    room.hears(1, ended());
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Reply));
    assert_eq!(room.card(1).line, "Found it.");

    room.goes_to(1);
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Reply));
}

#[test]
fn a_turn_that_ends_in_a_window_without_focus_is_not_read() {
    let mut room = at_work();
    room.looks_away();
    room.hears(1, said("Found it."));
    room.hears(1, ended());
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Reply));
}

#[test]
fn a_turn_without_an_answer_or_stopped_by_the_user_is_stopped() {
    let mut room = at_work();
    room.at_board(BoardAct::ShowBoard);
    room.hears(1, ended());
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Stopped));

    let mut room = at_work();
    room.at_board(BoardAct::ShowBoard);
    room.does(Intent::Stop { thread: 1 });
    let cancelled = json!({ "event": "turnEnded", "data": { "reason": "cancelled" } });
    room.hears(1, cancelled);
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Stopped));
}

#[test]
fn a_permission_comes_before_the_work_and_cannot_be_marked_as_done() {
    // TEST_POINT: R16
    let mut room = at_work();
    room.hears(1, asks_permission(1));
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Permission));
    assert!(!room.card(1).can_move);
    room.at_board(TO_DONE);
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Permission));
}

#[test]
fn done_holds_until_the_next_turn() {
    let mut room = replied_unseen();
    assert!(room.card(1).can_move);
    room.at_board(TO_DONE);
    assert_eq!(room.card_place(1), DONE);

    room.goes_to(1);
    room.does(Intent::Send(room.typed_in(1, "and now?")));
    assert_eq!(room.card_place(1), WORKING);
    assert_eq!(room.card(1).line, "");
}

#[test]
fn work_behind_the_turn_keeps_the_card_in_working() {
    // TEST_POINT: R8
    let mut room = at_work();
    room.at_board(BoardAct::ShowBoard);
    room.hears(1, said("They look for it."));
    room.hears(1, behind(true));
    room.hears(1, ended());
    assert_eq!(room.card_place(1), WORKING);
    assert!(!room.card(1).can_settle);
    room.hears(1, behind(false));
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Reply));
}

#[test]
fn a_turn_the_agent_starts_by_itself_counts_as_one() {
    // TEST_POINT: R7
    let mut room = replied_unseen();
    room.at_board(TO_DONE);
    room.hears(1, behind(true));
    room.hears(1, own_turn("began"));
    assert_eq!(room.card_place(1), WORKING);
    let text = json!({ "event": "text", "data": { "messageId": "own", "text": "It ended." } });
    room.hears(1, text);
    room.hears(1, own_turn("ended"));
    room.hears(1, behind(false));
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Reply));
    assert_eq!(room.card(1).line, "It ended.");
}

#[test]
fn a_server_that_is_lost_changes_only_a_thread_with_work() {
    // TEST_POINT: R7, a result must not fail when the server stops
    let mut room = replied_unseen();
    room.has_ended(1);
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Reply));
}

#[test]
fn work_that_was_cut_off_is_ready_after_a_restart() {
    // TEST_POINT: R7 and R30
    let mut room = at_work();
    room.at_board(BoardAct::ShowBoard);
    let mut room = room.restart();
    room.offers_agents(&[("fake", true)]);
    assert_eq!(room.card_place(1), READY);
    assert_eq!(room.card(1).line, "Harness was closed.");
    assert_eq!(room.card(1).go.as_deref(), Some("Go on."));
}

#[test]
fn threads_from_before_are_replies_and_keep_their_order() {
    // TEST_POINT: R9 and R13, nothing is in Done by itself, and the one that waits longest is first
    let mut room = Room::with_board(100, None);
    let cards = room.cards();
    assert_eq!(cards.len(), 100);
    let reply = needs_you(BoardLabel::Reply);
    assert!(cards.iter().all(|card| (card.column, card.label) == reply));
    assert_eq!((cards[0].thread, cards[99].thread), (1, 100));
}
