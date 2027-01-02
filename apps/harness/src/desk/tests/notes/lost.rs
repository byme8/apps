use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use rust_database::{Database, Entity};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::data_folder;
use crate::desk::tests::Room;
use crate::link::intent::Intent;
use crate::store::conversation::{FILE, Save};
use crate::store::images;
use crate::store::record::{GroupId, GroupRecord};
use crate::store::tests::support::{Scratch, png};
use crate::thread::ThreadId;
use crate::thread::topics::TopicsChange;
use crate::thread::transcript::Transcript;

const GROUP: u64 = 0;
const TOO_LARGE: usize = 2 * 1024 * 1024;

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "threads")]
struct NoThread {
    number: u8,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "groups")]
struct NoGroup {
    number: u8,
}

fn with_unreadable(threads: u64, groups: u64) -> Room {
    let scratch = Scratch::new();
    let database = Database::builder()
        .collection::<NoThread>()
        .collection::<NoGroup>()
        .open_or_migrate(data_folder(&scratch).join(FILE), |_| {})
        .expect("a database");
    let number = 1;
    let written = database.transaction(|tx| {
        for id in 1..=threads {
            let mut rows = tx.collection::<NoThread>()?;
            rows.insert(id, GROUP, &NoThread { number })?;
        }
        for id in 1..=groups {
            let mut rows = tx.collection::<NoGroup>()?;
            rows.insert(id, GROUP, &NoGroup { number })?;
        }
        Ok(())
    });
    written.expect("rows that nobody can read");
    drop(database);
    Room::in_data(scratch, None)
}

#[test]
fn threads_and_groups_that_cannot_be_read_are_counted_and_told_one_after_the_other() {
    let mut room = with_unreadable(2, 1);
    let both = "2 threads could not be read. 1 group could not be read.";
    assert_eq!(room.is_told().as_deref(), Some(both));
    room.does(Intent::HideNote);
    assert_eq!(room.is_told(), None);

    let mut room = with_unreadable(1, 0);
    let one = "1 thread could not be read.";
    assert_eq!(room.is_told().as_deref(), Some(one));
}

#[track_caller]
fn told_of(room: &mut Room, start: &str) -> String {
    let told = room.until_told(|told| told.is_some_and(|told| told.starts_with(start)));
    told.expect("a note")
}

#[test]
fn a_thread_that_can_never_be_saved_is_told() {
    let mut room = Room::with(1, Some(1));
    let folder = PathBuf::from(OsString::from_vec(b"/work/\xff".to_vec()));
    let thread = room.desk.store.new_thread("fake", &folder);
    room.desk.store.edit(thread, |record| record.started = true);
    let told = told_of(&mut room, "The state of a thread was not saved: ");
    assert!(told.contains("invalid UTF-8") && told.ends_with('.'));
    room.does(Intent::HideNote);
    assert_eq!(room.is_told(), None);
}

#[test]
fn a_group_or_a_setting_that_can_never_be_saved_is_told_and_saving_goes_on() {
    let mut room = Room::with(1, Some(1));
    room.desk.store.change(|saved| {
        saved.groups.push(GroupRecord {
            id: GroupId(9),
            name: "Group".to_string(),
            collapsed: false,
            notes: "n".repeat(TOO_LARGE),
            revision: 0,
            notes_by: None,
        });
    });
    let told = told_of(&mut room, "A group ");
    assert_eq!(told, "A group was not saved: record too large.");

    let mut room = Room::with(1, Some(1));
    room.desk.store.change(|saved| {
        let mode = "m".repeat(TOO_LARGE);
        saved.default_modes.insert("fake".to_string(), mode);
    });
    let told = told_of(&mut room, "The state of the window ");
    let window = "The state of the window was not saved: record too large.";
    assert_eq!(told, window);
    assert!(room.desk.store.is_saving());
    assert!(room.desk.note().is_some_and(|note| !note.is_failure));
}

#[test]
fn a_tool_call_that_can_never_be_saved_is_told_with_its_thread() {
    let mut room = Room::with(1, Some(1));
    let mut transcript = Transcript::default();
    let tool = json!({ "event": "tool", "data": { "id": "run", "title": "Runs" } });
    let tool = serde_json::from_value(tool).expect("an update");
    assert!(transcript.take(tool).is_none());
    let mut collected = transcript.collect();
    for change in &mut collected.entries {
        change.harness = "h".repeat(TOO_LARGE);
    }
    room.desk.store.conversations().save(Save {
        thread: ThreadId(1),
        harness: "fake".to_string(),
        folder: PathBuf::from("/work"),
        collected,
        sessions: Vec::new(),
        topics: TopicsChange::default(),
        pins: None,
        unsent: None,
        sub_agents: Vec::new(),
    });
    let told = told_of(&mut room, "A tool call ");
    let wanted = "A tool call in \u{201C}Thread 1\u{201D} was not saved: record too large.";
    assert_eq!(told, wanted);
}

#[test]
fn a_picture_that_cannot_be_deleted_is_told_until_it_is_gone() {
    let mut room = Room::with(2, Some(1));
    let data = room.scratch.file("data");
    let picture = images::keep(&data, ThreadId(2), &png()).expect("a picture");
    let path = images::folder_in(&data).join(&picture.0);
    fs::remove_file(&path).expect("the picture");
    fs::create_dir(&path).expect("something that is no file");
    room.desk
        .store
        .conversations()
        .remove(ThreadId(2), vec![picture]);

    let told = told_of(&mut room, "A removed conversation is not erased yet: ");
    assert!(told.ends_with(". Harness tries again."), "{told}");

    fs::remove_dir(&path).expect("what stood in the way");
    room.until_told(|told| told.is_none());
}

#[test]
fn removed_text_that_is_still_in_the_file_is_told_until_it_is_gone() {
    let mut room = Room::with(2, Some(1));
    let in_the_way = room.scratch.file("data").join("harness.db.shrinking");
    fs::create_dir(&in_the_way).expect("something that is no file");
    room.does(Intent::Remove { thread: 2 });

    let told = told_of(&mut room, "Removed text is still in harness.db: ");
    assert!(told.ends_with(". Harness tries again."), "{told}");
    assert!(room.desk.store.is_saving());

    fs::remove_dir(&in_the_way).expect("what stood in the way");
    room.until_told(|told| told.is_none());
}
