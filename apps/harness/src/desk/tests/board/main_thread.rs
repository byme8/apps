use super::{BoardAct, Room};
use crate::link::intent::Intent;

const ON: BoardAct = BoardAct::Switch { is_on: true };
const OFF: BoardAct = BoardAct::Switch { is_on: false };

#[test]
fn the_mode_shows_the_board_and_switching_it_off_goes_back() {
    // TEST_POINT: R1, off opens the last visited thread in place of the board
    let mut room = Room::with(3, Some(2));
    room.offers_agents(&[("fake", true)]);
    assert!(room.cards().is_empty());

    room.at_board(ON);
    assert_eq!(room.open(), None);
    assert_eq!(room.cards().len(), 3);

    room.at_board(OFF);
    assert_eq!(room.open(), Some(2));
    assert!(room.cards().is_empty());
}

#[test]
fn a_thread_that_is_open_stays_open_when_the_mode_goes_off() {
    let mut room = Room::with_board(3, Some(2));
    room.goes_to(3);
    room.at_board(OFF);
    assert_eq!(room.open(), Some(3));
}

#[test]
fn the_main_thread_is_no_card_and_cannot_be_settled_or_removed() {
    // TEST_POINT: R2
    let mut room = Room::with_board(2, None);
    let main = room.main_thread();
    assert!(room.cards().iter().all(|card| card.thread != main));

    room.does(Intent::Settle { thread: main });
    room.does(Intent::Remove { thread: main });
    assert!(room.dialog().is_none());
    let record = room.record(main).expect("the main thread");
    assert!(record.is_main && !record.settled);

    room.at_board(BoardAct::ShowMain);
    assert_eq!(room.open(), Some(main));
    room.at_board(BoardAct::ShowBoard);
    assert_eq!(room.open(), None);
    room.at_board(OFF);
    assert_ne!(room.open(), Some(main));
}

#[test]
fn only_an_agent_with_the_tools_of_harness_leads() {
    // TEST_POINT: R1 and R2, without one the mode stays off
    let mut room = Room::with(1, Some(1));
    room.offers_agents(&[("fake", false)]);
    room.at_board(ON);
    assert!(!room.desk.store.saved().apparatus.is_on);
    assert_eq!(room.open(), Some(1));

    room.offers_agents(&[("fake", false), ("able", true)]);
    room.at_board(ON);
    let main = room.main_thread();
    assert_eq!(room.record(main).expect("the main thread").harness, "able");
}

#[test]
fn the_mode_and_its_main_thread_are_kept_over_a_restart() {
    let room = Room::with_board(2, Some(1));
    let main = room.main_thread();
    let mut room = room.restart();
    room.offers_agents(&[("fake", true)]);
    assert!(room.desk.store.saved().apparatus.is_on);
    assert_eq!(room.main_thread(), main);
    assert_eq!(room.open(), None);
    assert_eq!(room.cards().len(), 2);
}
