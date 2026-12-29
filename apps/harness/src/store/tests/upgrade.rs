use std::path::PathBuf;

use rust_database::{Database, Entity};
use serde::{Deserialize, Serialize};

use super::support::Scratch;
use crate::store::conversation::{
    FILE, Open, StoredContentOfVersion2, StoredContentOfVersion3, StoredDelivery, StoredSender,
    read,
};
use crate::store::list::entities::{APP, GROUP, StoredApp, StoredSendMode};
use crate::store::list::older::StoredTab;
use crate::store::list::write::row;
use crate::thread::ThreadId;
use crate::thread::transcript::{Content, Delivery};

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "app")]
struct AppOfVersion1 {
    next: u64,
    last_harness: Option<String>,
    send_modes: Vec<StoredSendMode>,
    sidebar_width: Option<f32>,
    collapsed_folders: Vec<PathBuf>,
    tabs: Vec<StoredTab>,
    active_tab: Option<u64>,
    must_shrink: bool,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "app", version = 2, upgrade = no_older_app)]
struct AppOfVersion2 {
    next: u64,
    last_harness: Option<String>,
    send_modes: Vec<StoredSendMode>,
    sidebar_width: Option<f32>,
    collapsed_folders: Vec<PathBuf>,
    tabs: Vec<StoredTab>,
    active_tab: Option<u64>,
    must_shrink: bool,
    hides_details: bool,
}

fn no_older_app(version: u32, _: &[u8]) -> rust_database::Result<AppOfVersion2> {
    Err(format!("version {version}").into())
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "entries", ascending(by_position = (thread, position)))]
struct EntryOfVersion1 {
    thread: u64,
    position: u64,
    harness: String,
    content: StoredContentOfVersion2,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(
    name = "entries",
    version = 3,
    upgrade = no_older_entry,
    ascending(by_position = (thread, position))
)]
struct EntryOfVersion3 {
    thread: u64,
    position: u64,
    harness: String,
    content: StoredContentOfVersion3,
}

fn no_older_entry(version: u32, _: &[u8]) -> rust_database::Result<EntryOfVersion3> {
    Err(format!("version {version}").into())
}

fn written<T: Entity>(scratch: &Scratch, group: u64, id: u64, value: T) {
    let database = Database::builder()
        .collection::<T>()
        .open_or_migrate(scratch.file(FILE), |_| {})
        .expect("a database of an earlier version");
    database
        .transaction(|tx| tx.collection::<T>()?.insert(id, group, &value))
        .expect("a record");
}

fn upgraded(scratch: &Scratch) -> StoredApp {
    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");
    let found = row::<StoredApp>(&view, APP).expect("a readable record");
    found.expect("the app record").1
}

fn expected() -> StoredApp {
    StoredApp {
        next: 7,
        last_harness: Some("fake".to_string()),
        send_modes: vec![StoredSendMode {
            harness: "fake".to_string(),
            steers: true,
        }],
        sidebar_width: Some(300.0),
        collapsed_folders: vec![PathBuf::from("/work/a")],
        open: Some(3),
        must_shrink: true,
        ..StoredApp::default()
    }
}

fn tabs() -> Vec<StoredTab> {
    vec![StoredTab {
        thread: 3,
        pinned: true,
        preview: false,
    }]
}

#[test]
fn the_app_record_of_version_1_opens_as_version_3_with_every_field() {
    // TEST_POINT: an update of Harness must not lose the tabs and settings of an older one
    let scratch = Scratch::new();
    let new = expected();
    let old = AppOfVersion1 {
        next: new.next,
        last_harness: new.last_harness.clone(),
        send_modes: new.send_modes.clone(),
        sidebar_width: new.sidebar_width,
        collapsed_folders: new.collapsed_folders.clone(),
        tabs: tabs(),
        active_tab: Some(3),
        must_shrink: new.must_shrink,
    };
    written(&scratch, GROUP, APP, old);

    assert_eq!(upgraded(&scratch), new);
}

#[test]
fn the_app_record_of_version_2_opens_as_version_3_with_every_field() {
    // TEST_POINT: an update of Harness must keep whether the details card is hidden
    let scratch = Scratch::new();
    let new = StoredApp {
        hides_details: true,
        ..expected()
    };
    let old = AppOfVersion2 {
        next: new.next,
        last_harness: new.last_harness.clone(),
        send_modes: new.send_modes.clone(),
        sidebar_width: new.sidebar_width,
        collapsed_folders: new.collapsed_folders.clone(),
        tabs: tabs(),
        active_tab: Some(3),
        must_shrink: new.must_shrink,
        hides_details: true,
    };
    written(&scratch, GROUP, APP, old);

    assert_eq!(upgraded(&scratch), new);
}

#[test]
fn an_entry_of_version_1_opens_as_version_5() {
    // TEST_POINT: conversations written before breaks and look-ups existed stay readable
    let scratch = Scratch::new();
    let old = EntryOfVersion1 {
        thread: 1,
        position: 4,
        harness: "claude".to_string(),
        content: StoredContentOfVersion2::User {
            delivery: StoredDelivery::Delivered,
            message: Some("an old message".to_string()),
            is_steered: false,
        },
    };
    written(&scratch, 1, 1, old);

    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");
    let kept = read(&view, 1).expect("the conversation");

    let [entry] = &kept.entries[..] else {
        panic!("{} entries", kept.entries.len());
    };
    assert_eq!((entry.key, &*entry.harness), (4, "claude"));
    assert!(matches!(&entry.content, Content::Text(_)));
}

#[test]
fn an_entry_of_version_3_opens_as_version_5_with_every_field() {
    let scratch = Scratch::new();
    let old = EntryOfVersion3 {
        thread: 1,
        position: 4,
        harness: "claude".to_string(),
        content: StoredContentOfVersion3::User {
            delivery: StoredDelivery::Delivered,
            message: Some("uuid-4".to_string()),
            is_steered: true,
            from: Some(StoredSender {
                thread: 9,
                title: "The other thread".to_string(),
            }),
        },
    };
    written(&scratch, 1, 1, old);

    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");
    let kept = read(&view, 1).expect("the conversation");

    let [entry] = &kept.entries[..] else {
        panic!("{} entries", kept.entries.len());
    };
    assert_eq!((entry.key, &*entry.harness), (4, "claude"));
    let Content::Text(text) = &entry.content else {
        panic!("no message");
    };
    assert_eq!(text.uuid.as_deref(), Some("uuid-4"));
    assert_eq!(text.delivery, Delivery::Delivered);
    assert!(text.is_steered);
    let from = text.from.as_ref().expect("a sender");
    assert_eq!(
        (from.thread, &*from.title),
        (ThreadId(9), "The other thread")
    );
}
