use crate::desk::Note;
use crate::desk::tests::{MAIN, Room};
use crate::link::intent::Intent;

fn crashes(room: &mut Room, times: u32) {
    let window = MAIN;
    room.note(Note::Crashed { window, times });
}

#[test]
fn a_crash_keeps_the_thread_and_its_text_and_the_new_page_gets_everything() {
    let mut room = Room::with(1, Some(1));
    let old = room.subscribes();
    room.intend(Intent::Typed(room.typed_in(1, "before")));
    crashes(&mut room, 1);
    assert_eq!(room.kept_text(1), "before");
    let new = room.subscribes();
    let first = new.try_recv().expect("a batch");
    assert!(first.whole);
    assert_eq!(room.open(), Some(1));
    assert!(old.is_disconnected());
}

#[test]
fn a_quit_goes_on_when_the_page_crashes_before_its_answer() {
    let mut room = Room::with(1, Some(1));
    let _old = room.subscribes();
    room.does(Intent::Typed(room.typed_in(1, "before")));
    room.does(Intent::Quit);
    crashes(&mut room, 1);
    let _new = room.subscribes();
    room.flush_ends();
    assert!(room.desk.has_left());
    assert_eq!(room.restart().kept_text(1), "before");
}

#[test]
fn the_third_crash_opens_no_thread_and_says_why() {
    let mut room = Room::with(1, Some(1));
    room.intend(Intent::Typed(room.typed_in(1, "still here")));
    crashes(&mut room, 3);
    assert_eq!(room.open(), None);
    let note = room.desk.note().expect("a note");
    assert!(note.is_failure && note.text.starts_with("The window failed three times"));
    assert_eq!(room.kept_text(1), "still here");
    room.goes_to(1);
    assert_eq!(room.composed().1, "still here");
    assert_eq!(room.desk.note(), None);
}
