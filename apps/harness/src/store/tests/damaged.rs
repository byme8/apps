use std::path::Path;

use gpui::TestAppContext;

use super::support::{Scratch, flush, open, png};
use crate::store::{images, list_in};
use crate::thread::ThreadId;
use crate::thread::message::ImageFile;

const DATABASE: &str = "harness.db";

fn put_picture(scratch: &Scratch, thread: u64) -> ImageFile {
    let file = images::keep(scratch.path(), ThreadId(thread), &png()).expect("a kept picture");
    assert!(images::folder_in(scratch.path()).join(&file.0).exists());
    file
}

fn picture_exists(scratch: &Scratch, file: &ImageFile) -> bool {
    images::folder_in(scratch.path()).join(&file.0).exists()
}

#[test]
fn a_damaged_file_is_set_aside_under_a_new_name_each_time() {
    // TEST_POINT: a damaged file is never overwritten, and an earlier set-aside one is never replaced
    let scratch = Scratch::new();

    for (round, name) in ["harness.db.bad", "harness.db.bad-2", "harness.db.bad-3"]
        .into_iter()
        .enumerate()
    {
        let garbage = format!("not a database {round}");
        scratch.write(DATABASE, &garbage);

        let store = open(&scratch);

        let notices = store.notices();
        assert!(notices.iter().any(|note| note.contains(name)));
        assert_eq!(scratch.text(name), garbage);
        assert!(scratch.file(DATABASE).exists());
    }
    assert_eq!(scratch.text("harness.db.bad"), "not a database 0");
}

#[gpui::test]
fn a_second_instance_neither_saves_nor_deletes_a_picture(cx: &mut TestAppContext) {
    // TEST_POINT: two Harness windows on one data folder must not overwrite each other's threads
    let scratch = Scratch::new();
    let mut owner = open(&scratch);
    cx.update(|cx| {
        let id = owner.new_thread(cx, "claude", Path::new("/work"));
        owner.edit(cx, id, |record| record.started = true);
    });
    flush(&owner);
    let written = list_in(scratch.path());
    let picture = put_picture(&scratch, 1);

    let mut second = open(&scratch);

    let notices = second.notices();
    assert!(notices.iter().any(|note| note.contains("already open")));
    assert!(second.saved().threads.is_empty());
    cx.update(|cx| {
        let id = second.new_thread(cx, "claude", Path::new("/other"));
        second.edit(cx, id, |record| record.started = true);
        second.remove(cx, id);
    });
    second.discard_images(std::slice::from_ref(&picture));
    flush(&second);

    assert_eq!(list_in(scratch.path()), written);
    assert!(picture_exists(&scratch, &picture));
    assert!(second.failure().is_none());
}
