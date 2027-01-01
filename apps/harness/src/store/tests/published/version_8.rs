use rust_database::{Database, Entity, Layout};
use serde::{Deserialize, Serialize};

use super::super::support::Scratch;
use super::no_older;
use crate::store::conversation::{FILE, Open, read};
use crate::thread::transcript::Content;

#[derive(Entity, Serialize, Deserialize)]
#[entity(
    name = "entries",
    version = 8,
    upgrade = no_older,
    ascending(by_position = (thread, position))
)]
struct EntryOfVersion8 {
    thread: u64,
    position: u64,
    harness: String,
    content: ContentOfVersion8,
}

#[derive(Layout, Serialize, Deserialize)]
enum ContentOfVersion8 {
    User {
        delivery: DeliveryOfVersion8,
        message: Option<String>,
        is_steered: bool,
        from: Option<String>,
    },
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum DeliveryOfVersion8 {
    Waiting,
    Steered,
    Delivered,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "pieces", ascending(by_entry = (thread, entry)))]
struct Piece {
    thread: u64,
    entry: u64,
    generation: u32,
    start: u64,
    text: String,
}

#[test]
fn a_message_of_version_8_opens_without_a_time() {
    let scratch = Scratch::new();
    let database = Database::builder()
        .collection::<EntryOfVersion8>()
        .collection::<Piece>()
        .open_or_migrate(scratch.file(FILE), |_| {})
        .expect("a database of an earlier version");
    let message = EntryOfVersion8 {
        thread: 1,
        position: 1,
        harness: "claude".to_string(),
        content: ContentOfVersion8::User {
            delivery: DeliveryOfVersion8::Delivered,
            message: Some("uuid-1".to_string()),
            is_steered: true,
            from: None,
        },
    };
    let piece = Piece {
        thread: 1,
        entry: 1,
        generation: 0,
        start: 0,
        text: "Go on.".to_string(),
    };
    database
        .transaction(|tx| {
            let mut entries = tx.collection::<EntryOfVersion8>()?;
            entries.insert(1, 1, &message)?;
            tx.collection::<Piece>()?.insert(1, 1, &piece)
        })
        .expect("its records");
    drop(database);

    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");
    let kept = read(&view, 1).expect("the conversation");

    let [entry] = &kept.entries[..] else {
        panic!("{} entries", kept.entries.len());
    };
    let Content::Text(text) = &entry.content else {
        panic!("no message");
    };
    assert_eq!((text.text.as_str(), text.is_steered), ("Go on.", true));
    assert_eq!(text.uuid.as_deref(), Some("uuid-1"));
    assert_eq!(entry.at, None);
}
