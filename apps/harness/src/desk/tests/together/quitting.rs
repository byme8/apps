use crate::desk::Note;
use crate::desk::QuitBy;
use crate::desk::tests::Room;
use crate::link::around::together::NotesStep;
use crate::link::intent::Intent;

#[test]
fn unsaved_notes_hold_a_quit_and_ask_before_the_working_threads_do() {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.desk
        .store
        .change(|saved| super::grouped(saved, "Release", &[]));
    room.does(Intent::OpenNotes { group: 3 });
    room.writes(1, "Mine");
    room.does(Intent::Quit);
    assert_eq!(room.hears_host(), ["refuse_quit", "come_forward"]);
    assert!(room.notes_dialog().is_leaving);
    assert!(!room.desk.has_left());

    room.step(NotesStep::Discard);
    room.does(Intent::Quit);
    assert_eq!(room.asked().1, "Quit Harness?");
}

#[test]
fn letters_on_their_way_hold_a_quit_too() {
    let mut room = Room::with_notes("Ship it.");
    let batches = room.subscribes();
    room.note(Note::Quit { by: QuitBy::System });
    let shown: Vec<_> = batches.try_iter().collect();
    room.writes(1, "Mine");
    room.answers_flush(&shown, None);
    assert!(!room.desk.has_left());
    let notes = room.notes_dialog();
    assert_eq!((notes.text.as_str(), notes.is_leaving), ("Mine", true));
}

#[test]
fn notes_without_a_change_do_not_hold_a_quit() {
    let mut room = Room::with_notes("Ship it.");
    room.does(Intent::Quit);
    assert!(room.desk.has_left());
}

#[test]
fn the_question_about_working_threads_replaces_notes_without_a_change() {
    let mut room = Room::with_notes("Ship it.");
    room.starts_turn("go");
    room.does(Intent::Quit);
    assert_eq!(room.asked().1, "Quit Harness?");
}

#[test]
fn notes_that_are_saved_while_harness_stops_are_kept() {
    let mut room = Room::with_notes("Ship it.");
    room.starts_turn("go");
    let (left, _waiting) = flume::bounded(1);
    room.note(Note::Leave(left));
    let (put, text) = (1, "Ship it now.".to_string());
    room.step(NotesStep::Save { put, text });
    assert_eq!(room.notes_kept(), "Ship it now.");
}
