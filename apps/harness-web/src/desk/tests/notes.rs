mod lost;
mod slow;
mod stopped;

use std::time::{Duration, Instant};

use super::{LONGEST_WAIT, Room};
use crate::desk::Note;
use crate::link::intent::Intent;
use crate::store::tests::support::Scratch;

const LOOK_AGAIN: Duration = Duration::from_millis(20);

fn data_folder(scratch: &Scratch) -> std::path::PathBuf {
    let data = scratch.file("data");
    std::fs::create_dir_all(&data).expect("the data folder");
    data
}

impl Room {
    fn is_told(&mut self) -> Option<String> {
        self.note(Note::Troubled);
        self.desk.note().map(|note| note.text)
    }

    #[track_caller]
    fn until_told(&mut self, wanted: impl Fn(Option<&str>) -> bool) -> Option<String> {
        let end = Instant::now() + LONGEST_WAIT;
        loop {
            let told = self.is_told();
            if wanted(told.as_deref()) {
                return told;
            }
            assert!(Instant::now() < end, "never told, only {told:?}");
            std::thread::sleep(LOOK_AGAIN);
        }
    }
}

#[test]
fn a_damaged_store_is_told_until_the_user_hides_it() {
    let scratch = Scratch::new();
    std::fs::create_dir_all(scratch.file("data")).expect("the data folder");
    let database = scratch.file("data").join(crate::store::conversation::FILE);
    std::fs::write(&database, "this is no database at all").expect("a damaged file");
    let mut room = Room::in_data(scratch, None);
    room.note(Note::Troubled);
    let note = room.desk.note().expect("a note");
    let told = room.desk.store.notices().join(" ");
    assert_eq!(note.text, told);
    assert!(note.can_hide && !note.is_failure);
    room.does(Intent::HideNote);
    assert_eq!(room.desk.note(), None);
}

#[test]
fn a_first_one_that_does_not_answer_is_told_and_nothing_is_saved() {
    let first = Room::with(1, Some(1));
    let data = first.scratch.file("data");
    let mut store = crate::store::Store::open(data, None);
    assert!(store.wait_for_list(LONGEST_WAIT));
    assert!(!store.is_saving());
    let told = store.notices().join(" ");
    assert!(told.starts_with("Harness is already open but does not answer."));
}
