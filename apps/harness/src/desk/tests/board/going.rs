use super::{BoardAct, READY, Room, WORKING};
use crate::desk::tests::support::ended;
use crate::link::around::board::BoardPlace;
use crate::link::intent::Intent;
use crate::server::event::{Event, Failure};

const SURE: BoardAct = BoardAct::Go {
    thread: 1,
    is_sure: true,
};
const GO: BoardAct = BoardAct::Go {
    thread: 1,
    is_sure: false,
};

fn ready_with(text: &str) -> Room {
    let mut room = Room::with_board(1, None);
    room.turn_says(1, text);
    room.at_board(BoardAct::Move {
        thread: 1,
        to: BoardPlace::Ready,
    });
    assert_eq!(room.card_place(1), READY);
    room
}

fn times(room: &Room, words: &str) -> usize {
    let said = room.said_by(1).into_iter();
    said.filter(|text| text == words).count()
}

fn asked(room: &Room) -> Option<String> {
    let ask = room.desk.going.shown.ask.as_ref();
    ask.map(|ask| ask.text.clone())
}

fn ready_with_page(html: &str) -> Room {
    let mut room = Room::with_board(1, None);
    room.goes_to(1);
    room.starts_turn("go");
    room.page_comes(1, html);
    room.hears(1, ended());
    room.at_board(BoardAct::Move {
        thread: 1,
        to: BoardPlace::Ready,
    });
    room
}

#[test]
fn go_sends_once_and_leaves_what_is_in_the_message_box() {
    // TEST_POINT: R33
    let mut room = ready_with("The next step is the list.");
    room.does(Intent::Typed(room.typed_in(1, "my own words")));
    room.at_board(BoardAct::ShowBoard);
    room.at_board(GO);
    room.at_board(GO);
    assert_eq!(room.card_place(1), WORKING);
    assert_eq!(times(&room, "Yes, go ahead."), 1);
    assert_eq!(room.talk_of(1).unsent().text, "my own words");
    assert!(room.talk_of(1).unsent().queue.is_empty());
    assert_eq!(room.open(), None, "the board stays");
}

#[test]
fn go_asks_first_when_the_last_text_names_a_push() {
    // TEST_POINT: R33
    const TEXT: &str = "The tests pass. Shall I push it?";
    let mut room = ready_with(TEXT);
    room.at_board(SURE);
    assert_eq!(room.card_place(1), READY, "nothing was asked yet");
    assert_eq!(asked(&room).as_deref(), Some(TEXT));
    room.at_board(BoardAct::KeepBack);
    assert_eq!(asked(&room), None);

    room.at_board(GO);
    assert_eq!(room.card_place(1), READY);
    room.at_board(SURE);
    room.at_board(SURE);
    assert_eq!(room.card_place(1), WORKING);
    assert_eq!(times(&room, "Yes, go ahead."), 1);
    assert_eq!(asked(&room), None);
}

#[test]
fn the_question_goes_when_the_card_leaves_ready() {
    let mut room = ready_with("Shall I delete the old files?");
    room.at_board(GO);
    assert!(room.desk.going.shown.ask.is_some());
    room.at_board(BoardAct::Move {
        thread: 1,
        to: BoardPlace::Parked,
    });
    room.cards();
    assert!(room.desk.going.shown.ask.is_none());
}

#[test]
fn what_quitting_cut_off_goes_on_with_go_on() {
    // TEST_POINT: R7 and R33, a thread that is not loaded
    let mut room = Room::with_board(1, None);
    room.goes_to(1);
    room.starts_turn("go");
    room.at_board(BoardAct::ShowBoard);
    let mut room = room.restart();
    room.offers_agents(&[("fake", true)]);
    assert_eq!(room.card_place(1), READY);
    room.at_board(GO);
    room.at_board(GO);
    room.hears_until(|room| room.card_place(1) == WORKING);
    room.hears_until(|room| times(room, "Go on.") > 0);
    assert_eq!(times(&room, "Go on."), 1);
    assert_eq!(times(&room, "Yes, go ahead."), 0);
}

#[test]
fn go_asks_first_when_a_page_names_a_push_or_cannot_be_read() {
    // TEST_POINT: review findings 1 and 2
    let mut room = ready_with_page("<h1>All green</h1><p>Shall I push it?</p>");
    room.at_board(GO);
    room.hears_until(|room| asked(room).is_some());
    assert_eq!(asked(&room).as_deref(), Some("All green Shall I push it?"));
    assert_eq!(room.card_place(1), READY);

    let mut room = ready_with_page("<p>The next step is the list.</p>");
    std::fs::remove_file(room.page_file(1).expect("a page")).expect("its file");
    room.at_board(GO);
    room.hears_until(|room| asked(room).is_some());
    assert!(
        asked(&room)
            .expect("a question")
            .contains("could not be read")
    );
    assert_eq!(room.card_place(1), READY);
}

#[test]
fn a_page_without_risk_is_gone_on_with_at_once() {
    let mut room = ready_with_page("<p>The next step is the list.</p>");
    room.at_board(GO);
    room.hears_until(|room| times(room, "Yes, go ahead.") == 1);
    assert_eq!(room.card_place(1), WORKING);
}

#[test]
fn a_go_that_never_left_is_not_put_into_the_message_box() {
    // TEST_POINT: review finding 3, the user has sent a message behind it
    let mut room = Room::with_board(1, None);
    room.goes_to(1);
    room.starts_turn("go");
    let mut room = room.restart();
    room.offers_agents(&[("fake", true)]);
    room.at_board(GO);
    room.hears_until(|room| times(room, "Go on.") == 1);
    room.goes_to(1);
    room.does(Intent::Send(room.typed_in(1, "and the list")));
    let reason = Failure {
        message: "It ended.".to_string(),
        stderr: String::new(),
    };
    room.desk.route(Event::Closed { reason });
    room.pump();
    let unsent = room.talk_of(1).unsent();
    assert!(!unsent.text.contains("Go on."), "{}", unsent.text);
    let waits = unsent
        .queue
        .iter()
        .any(|message| message.text == "and the list");
    assert!(waits || unsent.text.contains("and the list"));
    assert!(unsent.queue.iter().all(|message| message.text != "Go on."));
}
