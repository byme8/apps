use crate::desk::tests::Room;
use crate::desk::tests::support::{ended, said};
use crate::desk::timers::Purpose;
use crate::link::intent::Intent;
use crate::server::command::Command;
use crate::server::event::Event;
use crate::thread::ThreadId;

fn idle(thread: u64) -> Purpose {
    Purpose::Idle(ThreadId(thread))
}

fn answered(room: &mut Room, thread: u64) {
    room.goes_to(thread);
    room.starts_turn("go");
    room.hears(thread, said("An answer."));
    room.hears(thread, ended());
}

#[test]
fn only_an_idle_thread_out_of_view_is_closed_after_its_time() {
    let mut room = Room::with(3, Some(1));
    room.goes_to(2);
    room.starts_turn("go");
    room.goes_to(3);
    room.does(Intent::Typed(room.typed_in(3, "x")));
    room.opens(3);
    assert!(!room.desk.timers.has(idle(3)));
    room.goes_to(1);
    assert!(room.desk.timers.has(idle(3)) && !room.desk.timers.has(idle(2)));
    assert!(room.closed().is_empty());
    room.is_due(idle(3));
    assert_eq!(room.closed(), [3]);

    room.hears(2, ended());
    room.is_due(idle(2));
    assert_eq!(room.closed(), [2]);
}

#[test]
fn a_thread_that_is_settled_while_it_is_open_is_closed_after_its_time() {
    let mut room = Room::with(2, Some(1));
    answered(&mut room, 1);
    room.does(Intent::Settle { thread: 1 });
    assert_ne!(room.open(), Some(1));
    room.is_due(idle(1));
    assert_eq!(room.closed(), [1]);
}

#[test]
fn a_thread_that_is_opened_again_is_not_closed() {
    let mut room = Room::with(2, Some(1));
    answered(&mut room, 1);
    room.goes_to(2);
    assert!(room.desk.timers.has(idle(1)));
    room.goes_to(1);
    assert!(!room.desk.timers.has(idle(1)));
}

#[test]
fn a_talk_that_is_saved_and_idle_at_once_is_saved_first() {
    let thread = ThreadId(7);
    assert!(Purpose::SaveTalk(thread) < Purpose::Idle(ThreadId(1)));
    assert!(Purpose::SaveUnsent(thread) < Purpose::Idle(ThreadId(1)));
}

#[test]
fn a_closed_thread_goes_on_with_its_session_when_the_user_types() {
    let mut room = Room::with(2, Some(1));
    answered(&mut room, 1);
    room.goes_to(2);
    room.is_due(idle(1));
    room.has_ended(1);
    room.to_agents();
    room.goes_to(1);
    assert_eq!(room.said_by(1), ["go", "An answer."]);
    assert!(room.to_agents().is_empty());
    room.does(Intent::Typed(room.typed_in(1, "go on")));
    let told = room.to_agents();
    assert!(matches!(&told[..], [Command::Resume { session, .. }] if session == "session-1"));
}

fn left_long_ago(room: &mut Room) {
    answered(room, 1);
    for thread in 2..=12 {
        room.goes_to(thread);
    }
    room.is_due(idle(1));
    room.has_ended(1);
}

#[test]
fn a_conversation_left_long_ago_is_dropped_and_read_again_whole() {
    let mut room = Room::with(12, Some(1));
    left_long_ago(&mut room);
    assert!(!room.desk.talks.contains_key(&ThreadId(1)));
    assert!(room.desk.talks.contains_key(&ThreadId(3)));
    room.goes_to(1);
    assert_eq!(room.said_by(1), ["go", "An answer."]);
}

#[test]
fn an_idle_thread_keeps_its_conversation_while_nothing_is_saved() {
    let mut room = Room::with(12, Some(1));
    room.desk.store.stop_saving();
    left_long_ago(&mut room);
    assert_eq!(room.said_by(1), ["go", "An answer."]);
}

#[test]
fn what_an_agent_says_with_its_last_event_is_written_down_before_the_talk_is_dropped() {
    let mut room = Room::with(12, Some(1));
    answered(&mut room, 1);
    for thread in 2..=12 {
        room.goes_to(thread);
    }
    room.is_due(idle(1));
    let title = serde_json::json!({ "event": "title", "data": { "title": "Late title" } });
    let update = serde_json::from_value(title).expect("an update");
    let thread = ThreadId(1);
    room.desk.route(Event::Update { thread, update });
    room.desk.route(Event::Ended { thread });
    assert!(!room.desk.talks.contains_key(&thread));
    let record = room.record(1).expect("the thread");
    assert_eq!(record.title.as_deref(), Some("Late title"));
}
