use crate::desk::tests::Room;
use crate::link::around::together::{NotesDialog, NotesStep, Theirs};
use crate::link::intent::Intent;
use crate::link::threads::Dialog;
use crate::store::record::GroupId;
use crate::thread::ThreadId;
use crate::thread::message::Sender;

pub(super) const GROUP: u64 = 3;

impl Room {
    pub(super) fn with_notes(text: &str) -> Self {
        let mut room = Self::made(2, |saved| {
            let group = super::grouped(saved, "Release", &[1]);
            let written = saved.change_notes(group, text, 0, None);
            written.expect("the notes");
        });
        room.does(Intent::OpenNotes { group: GROUP });
        room
    }

    pub(super) fn notes_dialog(&self) -> NotesDialog {
        match self.dialog() {
            Some(Dialog::Notes(notes)) => (**notes).clone(),
            _ => panic!("no notes"),
        }
    }

    pub(super) fn step(&mut self, step: NotesStep) {
        let dialog = self.number();
        self.does(Intent::Notes { dialog, step });
    }

    pub(super) fn writes(&mut self, put: u32, text: &str) {
        let text = text.to_string();
        self.step(NotesStep::Typed { put, text });
    }

    pub(super) fn saves(&mut self, put: u32, text: &str) {
        let text = text.to_string();
        self.step(NotesStep::Save { put, text });
    }

    pub(super) fn agent_writes(&mut self, text: &str) {
        let by = Sender {
            thread: ThreadId(2),
            title: "Earlier title".to_string(),
        };
        self.desk.store.change(|saved| {
            let revision = saved.group(GroupId(GROUP)).expect("the group").revision;
            let written = saved.change_notes(GroupId(GROUP), text, revision, Some(by));
            written.expect("the notes of the agent");
        });
    }

    pub(super) fn notes_kept(&self) -> String {
        let group = self.desk.store.saved().group(GroupId(GROUP));
        group.expect("the group").notes.clone()
    }
}

fn changed(text: &str) -> Theirs {
    Theirs {
        line: "\u{201C}Thread 2\u{201D} changed these notes while you were writing:".to_string(),
        text: text.to_string(),
    }
}

#[test]
fn notes_are_written_and_saved() {
    let mut room = Room::with_notes("Ship it.");
    let notes = room.notes_dialog();
    assert_eq!(
        (notes.name.as_str(), notes.text.as_str()),
        ("Release", "Ship it.")
    );
    assert_eq!((notes.put, notes.can_save), (1, false));
    room.writes(1, "Ship it on Friday.");
    assert!(room.notes_dialog().can_save);
    room.saves(1, "Ship it on\r\nMonday.");
    assert!(room.dialog().is_none());
    assert_eq!(room.notes_kept(), "Ship it on\nMonday.");
}

#[test]
fn notes_that_are_too_long_are_not_saved() {
    let mut room = Room::with_notes("");
    let long = "ї".repeat(16_001);
    room.saves(1, &long);
    assert!(!room.notes_dialog().can_save);
    assert_eq!(room.notes_kept(), "");
    room.saves(1, &long[2..]);
    assert_eq!(room.notes_kept().chars().count(), 16_000);
}

#[test]
fn notes_changed_meanwhile_replace_a_field_nobody_wrote_in() {
    let mut room = Room::with_notes("Ship it.");
    room.agent_writes("Wait.");
    room.pump();
    room.desk.refresh_list();
    let notes = room.notes_dialog();
    assert_eq!((notes.text.as_str(), notes.put), ("Wait.", 2));
    assert_eq!((notes.theirs, notes.can_save), (None, false));
    room.writes(1, "Ship it.");
    assert_eq!(room.notes_dialog().text, "Wait.");
    assert_eq!(room.notes_dialog().theirs, None);
}

#[test]
fn both_versions_are_shown_and_mine_is_kept() {
    let mut room = Room::with_notes("Ship it.");
    room.writes(1, "Ship it on Friday.");
    room.agent_writes("Wait.");
    room.saves(1, "Ship it on Friday.");
    let notes = room.notes_dialog();
    assert_eq!(notes.text, "Ship it on Friday.");
    assert_eq!(
        (notes.theirs, notes.can_save),
        (Some(changed("Wait.")), false)
    );
    assert_eq!(room.notes_kept(), "Wait.");
    room.step(NotesStep::KeepMine);
    assert!(room.notes_dialog().theirs.is_none() && room.notes_dialog().can_save);
    room.saves(1, "Ship it on Friday.");
    assert_eq!(room.notes_kept(), "Ship it on Friday.");
}

#[test]
fn theirs_takes_the_place_of_mine() {
    let mut room = Room::with_notes("Ship it.");
    room.writes(1, "Mine");
    room.agent_writes("");
    room.desk.refresh_list();
    let removed = "\u{201C}Thread 2\u{201D} removed these notes while you were writing.";
    assert_eq!(room.notes_dialog().theirs.expect("theirs").line, removed);
    room.step(NotesStep::UseTheirs);
    let notes = room.notes_dialog();
    assert_eq!((notes.text.as_str(), notes.put), ("", 2));
    assert!(notes.theirs.is_none() && !notes.can_save);
}

#[test]
fn letters_typed_before_the_change_was_seen_are_neither_lost_nor_saved_over_it() {
    let mut room = Room::with_notes("Ship it.");
    room.agent_writes("Wait.");
    room.desk.refresh_list();
    assert_eq!(room.notes_dialog().put, 2);
    room.saves(1, "Ship it now.");
    let notes = room.notes_dialog();
    assert_eq!((notes.text.as_str(), notes.put), ("Ship it now.", 3));
    assert_eq!(notes.theirs, Some(changed("Wait.")));
    assert_eq!(room.notes_kept(), "Wait.");

    room.saves(1, "Ship it now, please.");
    assert_eq!(room.notes_kept(), "Wait.");
    let notes = room.notes_dialog();
    assert_eq!(
        (notes.text.as_str(), notes.put),
        ("Ship it now, please.", 4)
    );
    room.step(NotesStep::KeepMine);
    room.saves(4, "Ship it now, please.");
    assert_eq!(room.notes_kept(), "Ship it now, please.");
}

#[test]
fn the_same_words_on_both_sides_are_no_conflict() {
    let mut room = Room::with_notes("Ship it.");
    room.writes(1, "Wait.");
    room.agent_writes("Wait.");
    room.desk.refresh_list();
    let notes = room.notes_dialog();
    assert_eq!((notes.theirs, notes.can_save), (None, false));

    let mut room = Room::with_notes("Ship it.");
    room.agent_writes("Wait.");
    room.desk.refresh_list();
    room.writes(1, "Wait.");
    assert_eq!(room.notes_dialog().theirs, None);
    room.writes(2, "Wait!");
    assert!(room.notes_dialog().can_save);
}

#[test]
fn keep_mine_does_not_answer_for_a_version_that_was_not_shown() {
    let mut room = Room::with_notes("Ship it.");
    room.writes(1, "Mine");
    room.agent_writes("Wait.");
    room.desk.refresh_list();
    room.agent_writes("Wait for me.");
    room.step(NotesStep::KeepMine);
    let notes = room.notes_dialog();
    assert_eq!(notes.theirs, Some(changed("Wait for me.")));
    room.step(NotesStep::KeepMine);
    assert!(room.notes_dialog().can_save);
}
