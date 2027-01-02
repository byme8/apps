mod before_lanes;
mod before_tasks;
mod with_five_columns;

use std::path::PathBuf;

use rust_database::{Database, Entity};
use serde::{Deserialize, Serialize};

use super::super::support::{Scratch, open};
use super::{FOLDER, no_older};
use crate::store::conversation::{FILE, StoredSender};
use crate::store::list::entities::{
    APP, GROUP, Pick, StoredLevel, StoredMode, StoredNotesSeen, StoredSendMode, StoredUnsent,
};
use crate::store::standing::{Apparatus, Standing};
use crate::thread::ThreadId;

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "app", version = 6, upgrade = no_older)]
struct App {
    next: u64,
    last_harness: Option<String>,
    send_modes: Vec<StoredSendMode>,
    sidebar_width: Option<f32>,
    collapsed_folders: Vec<PathBuf>,
    open: Option<u64>,
    must_shrink: bool,
    hides_details: bool,
    folders: Vec<PathBuf>,
    folder_filter: Vec<PathBuf>,
    default_modes: Vec<StoredMode>,
    side_panel_width: Option<u32>,
    symbol_folders: Vec<PathBuf>,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "threads", version = 3, upgrade = no_older)]
struct Thread {
    harness: String,
    folder: PathBuf,
    title: Option<String>,
    group: Option<u64>,
    picks: Vec<Pick>,
    unsent: StoredUnsent,
    started: bool,
    settled: bool,
    unseen: bool,
    created: u64,
    used: u64,
    last: u64,
    removed: bool,
    left_files: Vec<String>,
    parent: Option<u64>,
    creator: Option<StoredSender>,
    folded: bool,
    aside: bool,
    halted: bool,
    has_given_title: bool,
    notes_seen: Option<StoredNotesSeen>,
    mode_due: Option<StoredLevel>,
}

fn app() -> App {
    App {
        next: 9,
        last_harness: Some("fake".to_string()),
        send_modes: Vec::new(),
        sidebar_width: Some(300.0),
        collapsed_folders: Vec::new(),
        open: Some(3),
        must_shrink: false,
        hides_details: true,
        folders: Vec::new(),
        folder_filter: Vec::new(),
        default_modes: Vec::new(),
        side_panel_width: Some(520),
        symbol_folders: vec![PathBuf::from(FOLDER)],
    }
}

fn thread(title: &str, unseen: bool, parent: Option<u64>) -> Thread {
    Thread {
        harness: "fake".to_string(),
        folder: PathBuf::from(FOLDER),
        title: Some(title.to_string()),
        group: None,
        picks: Vec::new(),
        unsent: StoredUnsent::Nothing,
        started: true,
        settled: false,
        unseen,
        created: 11,
        used: 12,
        last: 0,
        removed: false,
        left_files: Vec::new(),
        parent,
        creator: None,
        folded: true,
        aside: false,
        halted: false,
        has_given_title: true,
        notes_seen: None,
        mode_due: Some(StoredLevel::Plan),
    }
}

#[test]
fn the_list_from_before_the_board_opens_with_every_thread_as_a_reply() {
    // TEST_POINT: R9, app version 6 and threads version 3: the mode is off, nothing else changes
    let scratch = Scratch::new();
    let database = Database::builder()
        .collection::<App>()
        .collection::<Thread>()
        .open_or_migrate(scratch.file(FILE), |_| {})
        .expect("a database of an earlier version");
    database
        .transaction(|tx| {
            tx.collection::<App>()?.insert(APP, GROUP, &app())?;
            let mut threads = tx.collection::<Thread>()?;
            threads.insert(3, GROUP, &thread("Exporter", false, None))?;
            threads.insert(4, GROUP, &thread("Columns", true, Some(3)))
        })
        .expect("its records");
    drop(database);

    let store = open(&scratch);
    assert!(store.is_saving());
    let saved = store.saved();
    assert_eq!(saved.apparatus, Apparatus::default());
    assert_eq!((saved.next, saved.open), (9, Some(ThreadId(3))));
    assert_eq!(saved.side_panel_width, Some(520));
    assert_eq!(saved.threads.len(), 2);
    for (id, unseen, parent) in [(3, false, None), (4, true, Some(ThreadId(3)))] {
        let thread = store.thread(ThreadId(id)).expect("the thread");
        assert_eq!((thread.standing, &*thread.line), (Standing::Reply, ""));
        assert_eq!((thread.since, thread.used), (12, 12));
        assert_eq!((thread.unseen, thread.parent), (unseen, parent));
        assert!(thread.folded && thread.has_given_title && thread.mode_due.is_some());
    }
}
