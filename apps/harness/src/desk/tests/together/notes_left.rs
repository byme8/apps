use super::notes::GROUP;
use crate::desk::tests::Room;
use crate::link::around::together::NotesStep;
use crate::link::intent::{Decision, Intent};
use crate::store::record::GroupId;

#[test]
fn unsaved_notes_are_left_only_after_a_question() {
    let mut room = Room::with_notes("Ship it.");
    room.writes(1, "Mine");
    room.step(NotesStep::Leave);
    assert!(room.notes_dialog().is_leaving);
    room.step(NotesStep::KeepEditing);
    assert!(!room.notes_dialog().is_leaving);
    room.step(NotesStep::Leave);
    room.step(NotesStep::Leave);
    assert!(!room.notes_dialog().is_leaving);
    room.step(NotesStep::Leave);
    room.writes(1, "Mine and more");
    assert!(!room.notes_dialog().is_leaving);
    room.step(NotesStep::Leave);
    room.step(NotesStep::Discard);
    assert!(room.dialog().is_none());
    assert_eq!(room.notes_kept(), "Ship it.");

    room.does(Intent::OpenNotes { group: GROUP });
    room.step(NotesStep::Leave);
    assert!(room.dialog().is_none());
}

#[test]
fn a_group_that_is_gone_keeps_the_text_and_cannot_be_saved() {
    let mut room = Room::with_notes("Ship it.");
    room.writes(1, "Mine");
    room.desk
        .store
        .change(|saved| saved.delete_group(GroupId(GROUP)));
    room.saves(1, "Mine too");
    let notes = room.notes_dialog();
    assert_eq!(notes.text, "Mine too");
    assert!(notes.is_gone && !notes.can_save);
}

#[test]
fn no_other_dialog_and_no_word_of_one_takes_the_notes_away() {
    let mut room = Room::with_notes("Ship it.");
    room.writes(1, "Mine");
    let dialog = room.number();
    for intent in [
        Intent::Rename { thread: 1 },
        Intent::NewGroup { with: None },
        Intent::RenameGroup { group: GROUP },
        Intent::DeleteGroup { group: GROUP },
        Intent::AskParent { thread: 1 },
        Intent::Settle { thread: 1 },
        Intent::Remove { thread: 1 },
        Intent::NewUnder { thread: 1 },
        Intent::OpenNotes { group: GROUP },
        Intent::Decide {
            dialog,
            choice: Decision::Cancel,
        },
        Intent::Name {
            dialog,
            text: "x".to_string(),
        },
        Intent::Choose { dialog, parent: 2 },
    ] {
        room.does(intent);
        assert_eq!(room.notes_dialog().text, "Mine");
    }
    assert_eq!(room.number(), dialog);
    assert!(room.settled().is_empty() && room.record(1).is_some());
}

#[test]
fn the_text_is_there_when_the_page_comes_again() {
    let mut room = Room::with_notes("Ship it.");
    room.writes(1, "Mine");
    let batches = room.subscribes();
    room.desk.show();
    let shown: Vec<_> = batches.try_iter().collect();
    let shown = format!("{shown:?}");
    assert!(shown.contains("Mine"), "{shown}");
}
