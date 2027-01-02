use serde_json::{Value, json};

use super::super::{
    BoardAct, BoardColumn, BoardLabel, DONE, Place, READY, Room, WORKING, needs_you,
};
use super::{Asked, answer, being_sorted};
use crate::desk::timers::Purpose;
use crate::link::around::board::BoardPlace;
use crate::link::intent::Intent;
use crate::server::command::Command;
use crate::server::event::{Event, Failure};
use crate::server::small::{SmallFailure, SmallPurpose};
use crate::thread::ThreadId;

const REPLY: Place = (BoardColumn::NeedsYou, Some(BoardLabel::Reply));

fn stopped_small(room: &Room) -> bool {
    room.to_agents().iter().any(|command| {
        let sorting = SmallPurpose::Sorting;
        matches!(command, Command::StopSmall { purpose, .. } if *purpose == sorting)
    })
}

fn switch(room: &mut Room) {
    room.at_board(BoardAct::Switch { is_on: false });
    room.at_board(BoardAct::Switch { is_on: true });
}

fn is_tried_again_when_switched_on(mut room: Room, old: &Asked) {
    assert_eq!(room.card_place(1), REPLY);
    assert!(room.asks_no_more());
    room.sorts(old, "ready", "Too late");
    assert_eq!(room.card_place(1), REPLY, "a late answer is dropped");
    switch(&mut room);
    let asked = room.asks_small();
    room.sorts(&asked, "ready", "The list");
    assert_eq!(room.card_place(1), READY);
}

#[test]
fn an_error_leaves_reply_and_is_tried_again_only_when_the_mode_is_switched_on() {
    // TEST_POINT: R32
    let wrong = json!({ "place": "done" });
    let outcomes: [Result<Value, SmallFailure>; 5] = [
        Err(SmallFailure::Other("broken".to_string())),
        Err(SmallFailure::TimeOut),
        Err(SmallFailure::Limit),
        Err(SmallFailure::SignIn),
        Ok(wrong),
    ];
    for outcome in outcomes {
        let (mut room, asked) = being_sorted();
        room.hears_small(&asked, outcome);
        is_tried_again_when_switched_on(room, &asked);
    }
}

#[test]
fn a_thread_that_takes_over_a_minute_is_given_up() {
    // TEST_POINT: stage step 4, 60 s for all of one thread
    let (mut room, asked) = being_sorted();
    room.is_due(Purpose::Sorting(ThreadId(1)));
    assert!(stopped_small(&room));
    is_tried_again_when_switched_on(room, &asked);
}

#[test]
fn a_server_that_is_lost_while_it_sorts_leaves_reply() {
    // TEST_POINT: R32, and the next server is asked again when the mode is switched on
    let (mut room, asked) = being_sorted();
    let connection = room.desk.connection.clone();
    let reason = Failure {
        message: "It ended.".to_string(),
        stderr: String::new(),
    };
    room.desk.route(Event::Closed { reason });
    room.pump();
    assert_eq!(room.card_place(1), REPLY);
    assert!(!room.desk.timers.has(Purpose::Sorting(ThreadId(1))));

    room.desk.connection = connection;
    room.offers_small();
    is_tried_again_when_switched_on(room, &asked);
}

#[test]
fn a_turn_that_starts_while_its_thread_is_sorted_is_not_overwritten() {
    // TEST_POINT: stage step 6
    let (mut room, asked) = being_sorted();
    room.starts_turn("and now?");
    room.sorts(&asked, "ready", "Too late");
    assert_eq!(room.card_place(1), WORKING);
    assert_eq!(room.card(1).line, "");
}

#[test]
fn what_the_user_does_meanwhile_counts_more_than_the_answer() {
    // TEST_POINT: stage step 6, moved and settled while the model works
    let (mut room, asked) = being_sorted();
    room.at_board(BoardAct::Move {
        thread: 1,
        to: BoardPlace::Done,
    });
    assert!(stopped_small(&room));
    room.sorts(&asked, "ready", "Too late");
    assert_eq!(room.card_place(1), DONE);

    let (mut room, asked) = being_sorted();
    room.does(Intent::Settle { thread: 1 });
    assert!(stopped_small(&room));
    room.hears_small(&asked, Ok(answer(true, "ready", "Too late")));
    assert_eq!(
        room.record(1).expect("a record").line,
        "The next step is the list."
    );
}

#[test]
fn with_the_mode_off_nothing_is_sorted() {
    // TEST_POINT: R32, stage step 6
    let (mut room, asked) = being_sorted();
    room.at_board(BoardAct::Switch { is_on: false });
    assert!(stopped_small(&room));
    room.sorts(&asked, "ready", "Too late");
    room.turn_says(1, "And so on.");
    assert!(room.asks_no_more());
    room.at_board(BoardAct::Switch { is_on: true });
    assert_eq!(
        room.card_place(1),
        needs_you(BoardLabel::Reply),
        "due from before"
    );
    assert_eq!(room.asks_small().thread, 1);
}
