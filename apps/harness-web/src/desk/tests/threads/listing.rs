use crate::desk::tests::Room;
use crate::desk::tests::showing::kinds;
use crate::desk::tests::support::{ended, said};
use crate::desk::timers::Purpose;
use crate::thread::ThreadId;

#[test]
fn a_talk_that_is_not_open_streams_and_sends_nothing_but_its_mark() {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.goes_to(2);
    room.desk.show();
    let batches = room.subscribes();
    batches.try_iter().for_each(drop);
    let made = room.desk.listing.made;
    for _ in 0..1_000 {
        room.hears(1, said("a piece "));
        room.desk.show();
    }
    assert_eq!(batches.try_iter().count(), 0);
    assert_eq!(room.desk.listing.made, made);

    room.hears(1, ended());
    room.desk.show();
    let sent: Vec<String> = batches.try_iter().flat_map(|batch| kinds(&batch)).collect();
    assert!(!sent.is_empty() && sent.iter().all(|kind| kind.starts_with("list")));
}

#[test]
fn an_event_of_one_talk_costs_one_talk() {
    let mut room = Room::with(5, Some(1));
    for thread in 2..=5 {
        room.goes_to(thread);
    }
    assert!(room.desk.touched.is_empty());
    let update = serde_json::from_value(said("x")).expect("an update");
    let thread = ThreadId(2);
    room.desk
        .route(crate::server::event::Event::Update { thread, update });
    assert_eq!(room.desk.touched.iter().collect::<Vec<_>>(), [&thread]);
}

#[test]
fn what_an_agent_says_out_of_view_is_saved_within_a_second() {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.goes_to(2);
    room.hears(1, said("Kept words."));
    room.is_due(Purpose::SaveTalk(ThreadId(1)));
    assert!(
        room.desk
            .store
            .conversations()
            .flush(crate::desk::tests::LONGEST_WAIT)
    );
    let room = room.restart();
    assert_eq!(room.open(), Some(2));
    let mut room = room;
    room.goes_to(1);
    assert_eq!(room.said_by(1), ["go", "Kept words."]);
}
