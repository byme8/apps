use serde_json::json;

use super::said_anew;
use super::{
    BoardAct, BoardColumn, BoardLabel, DONE, PARKED, Place, READY, Room, WORKING, needs_you,
};
use crate::desk::tests::support::ended;
use crate::link::around::board::BoardPlace;
use crate::link::intent::Intent;

const PLACES: [(BoardPlace, Place); 4] = [
    (BoardPlace::Ready, READY),
    (BoardPlace::Parked, PARKED),
    (BoardPlace::Done, DONE),
    (
        BoardPlace::NeedsYou,
        (BoardColumn::NeedsYou, Some(BoardLabel::Decide)),
    ),
];

fn to(to: BoardPlace) -> BoardAct {
    BoardAct::Move { thread: 1, to }
}

fn replied() -> Room {
    let mut room = Room::with_board(1, None);
    room.turn_says(1, "Found it.");
    room.at_board(BoardAct::ShowBoard);
    room
}

#[test]
fn a_card_goes_to_each_of_the_four_places_and_stays_there_over_a_restart() {
    // TEST_POINT: R16
    for (place, wanted) in PLACES {
        let mut room = replied();
        if place == BoardPlace::NeedsYou {
            room.at_board(to(place));
            assert_eq!(room.card_place(1), needs_you(BoardLabel::Reply));
            room.at_board(to(BoardPlace::Ready));
        }
        room.at_board(to(place));
        assert_eq!(room.card_place(1), wanted);
        room.goes_to(1);
        assert_eq!(room.card_place(1), wanted, "reading moves nothing");

        let mut room = room.restart();
        room.offers_agents(&[("fake", true)]);
        assert_eq!(room.card_place(1), wanted);
        let line = match place {
            BoardPlace::Parked => "You parked it. Found it.",
            _ => "Found it.",
        };
        assert_eq!(room.card(1).line, line);
    }
}

#[test]
fn a_cleared_conversation_has_nothing_to_go_on_with() {
    // TEST_POINT: R7 and R33
    let mut room = replied();
    room.goes_to(1);
    room.does(Intent::Send(room.typed_in(1, "/clear")));
    room.hears(1, ended());
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Reply));
    assert_eq!(room.card(1).line, "The conversation was cleared.");
    assert!(!room.card(1).can_be_ready);

    room.at_board(to(BoardPlace::Ready));
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Reply));
    room.at_board(to(BoardPlace::Parked));
    assert_eq!(room.card_place(1), PARKED);
}

#[test]
fn a_card_that_works_is_not_moved_and_the_next_turn_takes_a_moved_one_along() {
    // TEST_POINT: R9 and R16
    let mut room = replied();
    room.at_board(to(BoardPlace::Parked));
    room.goes_to(1);
    room.starts_turn("and now?");
    assert_eq!(room.card_place(1), WORKING);
    for (place, _) in PLACES {
        room.at_board(to(place));
        assert_eq!(room.card_place(1), WORKING);
    }
    room.hears(1, said_anew("It is so."));
    room.hears(1, ended());
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Reply));
}

#[test]
fn with_the_mode_off_only_done_is_open() {
    // TEST_POINT: R29
    let mut room = replied();
    room.at_board(BoardAct::Switch { is_on: false });
    room.at_board(to(BoardPlace::Parked));
    room.at_board(BoardAct::Switch { is_on: true });
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Reply));
    room.at_board(BoardAct::Switch { is_on: false });
    room.at_board(to(BoardPlace::Done));
    room.at_board(BoardAct::Switch { is_on: true });
    assert_eq!(room.card_place(1), DONE);
}

#[test]
fn done_in_a_conversation_opens_the_next_that_needs_the_user_else_the_board() {
    // TEST_POINT: R18
    let mut room = Room::with_board(2, None);
    room.turn_says(2, "Look at it.");
    room.turn_says(1, "Found it.");
    room.at_board(to(BoardPlace::Done));
    assert_eq!(room.open(), Some(2));
    room.at_board(BoardAct::Move {
        thread: 2,
        to: BoardPlace::Done,
    });
    assert_eq!(room.open(), None);
}

#[test]
fn a_failed_card_is_moved_like_the_others() {
    let mut room = Room::with_board(1, None);
    room.goes_to(1);
    room.starts_turn("go");
    let failed = json!({ "event": "failed", "data": {
        "kind": "agent", "message": "529", "detail": "", "sessionEnded": false,
    } });
    room.hears(1, failed);
    assert_eq!(room.card_place(1), needs_you(BoardLabel::Failed));
    room.at_board(to(BoardPlace::Done));
    assert_eq!(room.card_place(1), DONE);
}
