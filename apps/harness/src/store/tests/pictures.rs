use std::path::Path;

use super::support::{Scratch, flush, open, png};
use crate::store::images::{self, Refusal};
use crate::store::{Store, list_in};
use crate::thread::ThreadId;
use crate::thread::message::{ImageFile, Message};

fn exists(scratch: &Scratch, file: &ImageFile) -> bool {
    images::folder_in(scratch.path()).join(&file.0).exists()
}

fn counter(file: &ImageFile) -> u64 {
    let stem = file.0.rsplit_once('.').map_or("", |(stem, _)| stem);
    stem.split_once('-')
        .and_then(|(_, counter)| counter.parse().ok())
        .expect("a numbered picture")
}

fn started_with(store: &mut Store, file: &ImageFile) -> ThreadId {
    let id = store.new_thread("claude", Path::new("/work"));
    store.edit(id, |record| {
        record.started = true;
        record.unsent.images.push(file.clone());
    });
    id
}

#[test]
fn a_picture_is_gone_after_it_is_sent_but_not_while_a_record_still_names_it() {
    // TEST_POINT: R11, an unsent picture is kept for the restart and deleted once it is sent
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let file = images::keep(scratch.path(), ThreadId(1), &png()).expect("a kept picture");
    let id = started_with(&mut store, &file);

    store.discard_images(std::slice::from_ref(&file));
    flush(&store);
    assert!(exists(&scratch, &file));

    store.edit(id, |record| record.unsent.images.clear());
    store.discard_images(std::slice::from_ref(&file));
    flush(&store);
    assert!(!exists(&scratch, &file));
}

#[test]
fn a_picture_in_a_queued_message_is_kept_and_removing_the_thread_deletes_it() {
    // TEST_POINT: R11, queued and steered messages carry their pictures until they are sent
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let file = images::keep(scratch.path(), ThreadId(1), &png()).expect("a kept picture");
    let id = started_with(&mut store, &file);
    store.edit(id, |record| {
        record.unsent.images.clear();
        let message = Message {
            text: "look".into(),
            images: vec![file.clone()],
            ..Message::default()
        };
        record.unsent.queue.push(message);
    });

    store.discard_images(std::slice::from_ref(&file));
    flush(&store);
    assert!(exists(&scratch, &file));

    store.remove(id);
    flush(&store);
    assert!(!exists(&scratch, &file));
}

#[test]
fn a_picture_number_is_not_used_twice_even_after_its_file_is_gone() {
    // TEST_POINT: a number that was handed out must not name a second picture, which would show wrongly
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let first = images::keep(scratch.path(), ThreadId(1), &png()).expect("a kept picture");
    let id = started_with(&mut store, &first);
    store.edit(id, |record| record.unsent.images.clear());
    store.discard_images(std::slice::from_ref(&first));
    flush(&store);
    assert!(!exists(&scratch, &first));

    let second = images::keep(scratch.path(), ThreadId(1), &png()).expect("a kept picture");

    assert_ne!(first, second);
    assert!(counter(&second) > counter(&first));
}

#[test]
fn removed_threads_and_their_pictures_are_gone_when_the_store_ends() {
    // TEST_POINT: a removal that waits behind other writes is still done, before the pictures go
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let file = images::keep(scratch.path(), ThreadId(1), &png()).expect("a kept picture");
    let pictured = started_with(&mut store, &file);
    let plain = store.new_thread("claude", Path::new("/work"));

    store.remove(plain);
    store.remove(pictured);
    flush(&store);
    drop(store);

    assert!(!exists(&scratch, &file));
    assert!(list_in(scratch.path()).threads.is_empty());
}

#[test]
fn something_that_is_not_a_picture_is_refused_and_leaves_no_file() {
    // TEST_POINT: stage 7, a pasted file that is no image is refused before it is saved
    let scratch = Scratch::new();

    let refused = images::keep(scratch.path(), ThreadId(1), b"this is not a picture");

    assert_eq!(refused, Err(Refusal::NotAnImage));
    let folder = images::folder_in(scratch.path());
    let left = std::fs::read_dir(folder).map_or(0, |entries| entries.count());
    assert_eq!(left, 0);
}
