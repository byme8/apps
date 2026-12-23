use std::fs::{self, OpenOptions};
use std::path::Path;

use gpui::TestAppContext;
use rust_database::{Database, Entity, Query};
use serde::{Deserialize, Serialize};

use super::support::{Scratch, flush, open, png};
use crate::store::conversation::{FILE, Open, all};
use crate::store::images;
use crate::thread::ThreadId;

const CACHE: usize = 1024 * 1024;

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "of_a_later_version")]
struct Later {
    text: String,
}

fn later(path: &Path) -> Database {
    Database::builder()
        .collection::<Later>()
        .open_or_migrate(path, |_| {})
        .expect("a database of a later version")
}

fn kept(database: &Database) -> (u64, Vec<Later>) {
    let peer = database.peer(CACHE).expect("a reader");
    peer.sync().expect("the newest revision");
    let view = peer.snapshot();
    let rows = all(&view, Query::<Later>::group(1)).expect("the records");
    (
        view.revision(),
        rows.into_iter().map(|row| row.value).collect(),
    )
}

#[gpui::test]
fn a_database_of_a_newer_version_is_left_alone_and_nothing_is_saved(cx: &mut TestAppContext) {
    // TEST_POINT: R18, going back to an older Harness must not cost the threads of the newer one
    let scratch = Scratch::new();
    let newer = later(&scratch.file(FILE));
    let record = Later {
        text: "from the future".to_string(),
    };
    newer
        .transaction(|tx| tx.collection::<Later>()?.create(1, &record).map(drop))
        .expect("a record");
    let before = kept(&newer);
    drop(newer);
    let length = fs::metadata(scratch.file(FILE))
        .expect("the database")
        .len();

    let mut store = open(&scratch);

    let notices = store.notices();
    assert!(
        notices.iter().any(|note| note.contains("newer version")),
        "{notices:?}"
    );
    assert!(!store.is_saving());
    cx.update(|cx| {
        let id = store.new_thread(cx, "claude", Path::new("/work"));
        store.edit(cx, id, |record| record.started = true);
    });
    flush(&store);
    drop(store);
    assert!(!scratch.file("harness.db.bad").exists());
    let after = fs::metadata(scratch.file(FILE))
        .expect("the database")
        .len();
    assert_eq!(after, length);
    assert_eq!(kept(&later(&scratch.file(FILE))), before);
}

#[test]
fn a_database_that_was_cut_off_is_set_aside_and_a_new_one_starts() {
    // TEST_POINT: R18, a file that lost its end counts as damaged and is kept for repair
    let scratch = Scratch::new();
    drop(Open::at(scratch.path()).expect("a database"));
    let path = scratch.file(FILE);
    let length = fs::metadata(&path).expect("the database").len();
    let file = OpenOptions::new()
        .write(true)
        .open(&path)
        .expect("the database");
    file.set_len(length / 2).expect("a shorter file");
    let cut = fs::read(&path).expect("the cut file");

    let store = open(&scratch);

    let notices = store.notices();
    assert!(
        notices.iter().any(|note| note.contains("harness.db.bad")),
        "{notices:?}"
    );
    assert!(store.is_saving());
    let kept = fs::read(scratch.file("harness.db.bad")).expect("the set-aside file");
    assert!(kept == cut, "the set-aside file changed");
}

#[test]
fn a_damaged_database_costs_no_picture_now_or_at_the_next_start() {
    // TEST_POINT: R18, the set-aside file still names the pictures, so no sweep may delete them
    let scratch = Scratch::new();
    let picture = images::keep(scratch.path(), ThreadId(1), &png()).expect("a kept picture");
    let shown = images::folder_in(scratch.path()).join(&picture.0);
    scratch.write(FILE, "not a database");

    for _ in 0..2 {
        let store = open(&scratch);
        flush(&store);
        drop(store);
        assert!(shown.exists());
    }
}
