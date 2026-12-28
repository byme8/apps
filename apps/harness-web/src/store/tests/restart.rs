use std::fs::{self, File};
use std::path::Path;
use std::time::Duration;

use super::roundtrip::filled;
use super::support::{Scratch, flush, open};
use crate::store::conversation::FILE;

#[test]
fn the_list_survives_a_store_that_was_never_closed() {
    // TEST_POINT: R15, after a crash the list, groups, tabs, settings and unsent text are there
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    filled(&mut store);
    store.change(|saved| saved.groups[0].collapsed = true);
    flush(&store);
    let killed = Scratch::new();
    fs::copy(scratch.file(FILE), killed.file(FILE)).expect("the file as a crash leaves it");

    let again = open(&killed);

    assert!(again.notices().is_empty());
    assert_eq!(again.saved(), store.saved());
}

#[test]
fn the_old_thread_file_and_its_copies_are_deleted_at_the_first_start() {
    // TEST_POINT: R15, the old file is not read, and its text does not stay on the disk
    let scratch = Scratch::new();
    let old = [
        "threads.json",
        "threads.json.bad",
        "threads.json.bad-2",
        "threads.json.123.tmp",
    ];
    for name in old {
        scratch.write(name, "{\"threads\":[]}");
    }
    scratch.write("threads.json.mine", "kept");

    let store = open(&scratch);

    assert!(store.saved().threads.is_empty());
    for name in old {
        assert!(!scratch.file(name).exists(), "{name} is still there");
    }
    assert!(scratch.file("threads.json.mine").exists());
}

#[test]
fn a_database_that_is_let_go_a_moment_later_is_opened() {
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    store.new_thread("claude", Path::new("/work"));
    flush(&store);
    drop(store);
    let held = File::open(scratch.file(FILE)).expect("the database");
    held.lock().expect("the lock of the database");
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        drop(held);
    });

    let store = open(&scratch);

    assert_eq!(store.notices(), Vec::<String>::new());
    assert!(store.is_saving());
    letting_go.join().expect("the lock is let go");
}
