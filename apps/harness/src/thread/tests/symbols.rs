use super::support::{ID, ended, heard, idle, opened, opened_with, send};
use crate::server::event::Event;
use crate::thread::Thread;
use crate::thread::message::MessageId;

fn switched_on() -> Thread {
    let mut thread = idle();
    thread.begins_with(true);
    assert!(thread.symbols_notice().is_some());
    thread
}

fn tell(thread: &mut Thread) -> MessageId {
    let message = send(thread, "go");
    thread.apply(Event::Taken {
        thread: ID,
        message,
    });
    assert_eq!(thread.symbols_notice(), None);
    message
}

fn comes_back(thread: &mut Thread, read: Vec<String>) {
    thread.close();
    assert!(thread.opening());
    thread.begins_with(true);
    thread.apply(opened_with(ID, "session-1", read));
}

#[test]
fn the_notice_of_the_switch_goes_out_with_one_message() {
    let mut thread = switched_on();

    tell(&mut thread);
    heard(&mut thread, ended("endTurn"));

    assert_eq!(thread.symbols_notice(), None);
}

#[test]
fn a_new_session_knows_the_switch_from_its_start() {
    let mut thread = Thread::new(ID);
    assert!(thread.opening());
    thread.begins_with(true);

    thread.apply(opened(ID, "session-1"));

    assert_eq!(thread.symbols_notice(), None);
}

#[test]
fn a_notice_that_a_crash_lost_goes_out_again() {
    let mut thread = switched_on();
    tell(&mut thread);

    comes_back(&mut thread, Vec::new());

    assert!(thread.symbols_notice().is_some());
}
