use std::fs;

use gpui::TestAppContext;

use super::roundtrip::filled;
use super::support::{Scratch, flush, open};
use crate::store::conversation::FILE;

#[gpui::test]
fn the_list_survives_a_store_that_was_never_closed(cx: &mut TestAppContext) {
    // TEST_POINT: R15, after a crash the list, groups, tabs, settings and unsent text are there
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    filled(&mut store, cx);
    cx.update(|cx| {
        store.change(cx, |saved| saved.groups[0].collapsed = true);
    });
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
