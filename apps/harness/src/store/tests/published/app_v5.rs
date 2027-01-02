use std::path::PathBuf;

use rust_database::{Database, Entity};
use serde::{Deserialize, Serialize};

use super::super::support::Scratch;
use super::no_older;
use crate::store::conversation::{FILE, Open};
use crate::store::list::entities::{
    APP, GROUP, StoredApp, StoredApparatus, StoredBoards, StoredMode, StoredSendMode,
};
use crate::store::list::write::row;

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "app", version = 5, upgrade = no_older)]
struct AppOfVersion5 {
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
        collapsed_folders: vec![PathBuf::from("/work/closed")],
        open: Some(3),
        must_shrink: true,
        hides_details: true,
        folders: vec![PathBuf::from("/work/added")],
        folder_filter: vec![PathBuf::from("/work/a")],
        default_modes: vec![StoredMode {
            harness: "fake".to_string(),
            mode: "plan".to_string(),
        }],
        side_panel_width: Some(520),
        symbol_folders: Vec::new(),
        apparatus: StoredApparatus::default(),
        boards: StoredBoards::default(),
        is_returned: false,
    }
}

#[test]
fn the_app_record_of_version_5_opens_with_every_field() {
    // TEST_POINT: an update of Harness keeps every setting, and symbol tools are off at first
    let scratch = Scratch::new();
    let new = expected();
    let old = AppOfVersion5 {
        next: new.next,
        last_harness: new.last_harness.clone(),
        send_modes: new.send_modes.clone(),
        sidebar_width: new.sidebar_width,
        collapsed_folders: new.collapsed_folders.clone(),
        open: new.open,
        must_shrink: new.must_shrink,
        hides_details: new.hides_details,
        folders: new.folders.clone(),
        folder_filter: new.folder_filter.clone(),
        default_modes: new.default_modes.clone(),
        side_panel_width: new.side_panel_width,
    };
    let database = Database::builder()
        .collection::<AppOfVersion5>()
        .open_or_migrate(scratch.file(FILE), |_| {})
        .expect("a database of an earlier version");
    database
        .transaction(|tx| tx.collection::<AppOfVersion5>()?.insert(APP, GROUP, &old))
        .expect("its record");
    drop(database);

    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");
    let found = row::<StoredApp>(&view, APP).expect("a readable record");

    assert_eq!(found.expect("the app record").1, new);
}
