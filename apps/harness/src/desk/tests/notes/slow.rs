use std::time::Duration;

use crate::desk::tests::{LONGEST_WAIT, Room};
use crate::desk::timers::Purpose;
use crate::link::intent::Intent;
use crate::store::Doing;
use crate::store::tests::support::Scratch;

const OPENING: &str = "Harness is opening its saved threads.";
const ERASING: &str = "Harness is erasing removed conversations. Threads open when that is done.";
const UNSAID: Duration = Duration::from_secs(1);

fn is_told_after_a_second(room: &mut Room, doing: Doing, words: &str) {
    room.desk.store.set_doing(Some(doing));
    assert_eq!(room.is_told(), None);
    assert!(room.desk.timers.has(Purpose::NoteDoing));

    std::thread::sleep(UNSAID);
    let note = room.desk.note().expect("a note");
    assert_eq!(note.text, words);
    assert!(note.can_hide && !note.is_failure);

    room.desk.store.set_doing(None);
    assert_eq!(room.is_told(), None);
}

#[test]
fn a_list_that_takes_long_is_told_after_a_second_and_until_it_is_there() {
    let mut room = Room::before_the_list(Scratch::new(), None);
    let saved = room.desk.store.listed().recv().expect("the list");
    assert!(room.desk.store.conversations().flush(LONGEST_WAIT));
    is_told_after_a_second(&mut room, Doing::Opening, OPENING);

    room.does(Intent::New { folder: None });
    assert!(room.desk.store.saved().threads.is_empty());
    assert_eq!(room.open(), None);

    room.desk.listed(saved);
    assert!(room.desk.store.is_listed());
}

#[test]
fn erasing_that_takes_long_is_told_after_a_second_and_until_it_is_done() {
    let mut room = Room::with(1, Some(1));
    is_told_after_a_second(&mut room, Doing::Erasing, ERASING);
}
