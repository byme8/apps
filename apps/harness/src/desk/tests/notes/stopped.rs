use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use super::data_folder;
use crate::desk::tests::Room;
use crate::desk::tests::support::saved;
use crate::link::intent::Intent;
use crate::store::conversation::FILE;
use crate::store::tests::support::Scratch;

const STOPPED: &str =
    "Changes are not saved: the part of Harness that saves them has stopped. Start Harness again.";
const UNREAD: &str = "This conversation cannot be read: Harness has stopped reading conversations.";
const NOTHING_SAVED: &str = ". Its threads are not shown, and nothing is saved.";

#[test]
fn a_writer_that_stopped_is_told_as_a_failure() {
    let mut room = Room::with(1, Some(1));
    room.desk.store.conversations().break_worker();
    room.until_told(|told| told == Some(STOPPED));
    assert!(room.desk.note().is_some_and(|note| note.is_failure));
    assert!(!room.desk.store.is_saving());
}

#[test]
fn a_conversation_that_nobody_reads_any_more_says_so_and_offers_retry() {
    let mut room = Room::with(2, Some(1));
    room.desk.store.conversations().break_worker();
    room.until_told(|told| told == Some(STOPPED));
    room.goes_to(2);
    for _ in 0..2 {
        while room.talk().unreadable().is_none() {
            let note = room.notes.recv_timeout(super::LONGEST_WAIT);
            room.note(note.expect("the answer of the store"));
        }
        let trouble = room.talk().standing().trouble.expect("a card");
        let title: String = trouble.title.iter().map(|piece| &*piece.text).collect();
        assert_eq!(title, UNREAD);
        room.intend(Intent::Retry { thread: 2 });
        assert_eq!(room.talk().unreadable(), None);
    }
}

fn is_not_opened(mut room: Room, why: &str) {
    let told = room.is_told().expect("a note");
    let told = told.strip_prefix("harness.db could not be opened: ");
    let told = told.and_then(|told| told.strip_suffix(NOTHING_SAVED));
    assert!(told.is_some_and(|told| told.starts_with(why)), "{told:?}");
    assert!(!room.desk.store.is_saving());
    assert!(room.desk.store.saved().threads.is_empty());
}

#[test]
fn a_database_that_cannot_be_opened_is_told_and_left_as_it_is() {
    let first = Room::with(1, Some(1));
    let Room { desk, scratch, .. } = first;
    drop(desk);
    let data = scratch.file("data");
    let before = fs::read(data.join(FILE)).expect("the database");
    let lock = data.join("harness.db.lock");
    fs::remove_file(&lock).expect("the lock of the database");
    fs::create_dir(&lock).expect("something in its place");

    let room = Room::in_data(scratch, None);

    let is_kept = fs::read(data.join(FILE)).is_ok_and(|kept| kept == before);
    is_not_opened(room, "Is a directory");
    assert!(is_kept);
}

#[test]
fn a_damaged_database_that_cannot_be_set_aside_is_told_and_kept() {
    let scratch = Scratch::new();
    let start = saved(&scratch, 1, Some(1));
    let Room { desk, scratch, .. } = Room::keeping(scratch, start);
    drop(desk);
    let data = data_folder(&scratch);
    fs::write(data.join(FILE), "no database").expect("a damaged file");
    fs::set_permissions(&data, Permissions::from_mode(0o500)).expect("a folder to read only");

    let room = Room::in_data(scratch, None);

    let is_kept = fs::read(data.join(FILE)).is_ok_and(|kept| kept == b"no database");
    fs::set_permissions(&data, Permissions::from_mode(0o700)).expect("a folder to write in");
    is_not_opened(
        room,
        "it is damaged and could not be set aside: Permission denied",
    );
    assert!(is_kept);
}
