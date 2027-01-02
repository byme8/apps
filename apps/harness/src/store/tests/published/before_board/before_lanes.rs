use std::path::PathBuf;

use rust_database::{Database, Entity};
use serde::{Deserialize, Serialize};

use crate::store::boards::{BoardKey, Boards, GroupBy};
use crate::store::conversation::{FILE, Open};
use crate::store::list::entities::{
    APP, GROUP, StoredApp, StoredApparatus, StoredBoards, StoredMode, StoredSendMode,
};
use crate::store::list::write::row;
use crate::store::tests::published::no_older;
use crate::store::tests::support::{Scratch, flush, open};

const LAYOUT: &str = "#bd4f10769e8fe3e9";

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "app", version = 7, upgrade = no_older)]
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
    apparatus: StoredApparatus,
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
        symbol_folders: vec![PathBuf::from("/work/symbols")],
        apparatus: StoredApparatus {
            is_on: true,
            main: Some(5),
        },
        boards: StoredBoards::default(),
        is_returned: false,
    }
}

#[test]
fn the_app_record_of_version_7_opens_with_every_field_and_one_board() {
    let layout = App::codec_id();
    assert!(layout.ends_with(LAYOUT), "{layout}");
    let scratch = Scratch::new();
    let new = expected();
    let old = App {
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
        symbol_folders: new.symbol_folders.clone(),
        apparatus: new.apparatus.clone(),
    };
    let database = Database::builder()
        .collection::<App>()
        .open_or_migrate(scratch.file(FILE), |_| {})
        .expect("a database of version 7");
    database
        .transaction(|tx| tx.collection::<App>()?.insert(APP, GROUP, &old))
        .expect("its record");
    drop(database);

    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");
    let found = row::<StoredApp>(&view, APP).expect("a readable record");
    assert_eq!(found.expect("the app record").1, new);
}

#[test]
fn the_boards_are_read_as_they_were_written_and_a_missing_group_goes() {
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let mut kept = None;
    store.change(|saved| {
        let group = BoardKey::Group(saved.add_group("Release".to_string()));
        let gone = BoardKey::Group(crate::store::record::GroupId(99));
        let folder = BoardKey::Folder(PathBuf::from("/work/a"));
        saved.boards = Boards {
            group_by: GroupBy::Group,
            order: vec![
                BoardKey::NoGroup,
                gone.clone(),
                group.clone(),
                folder.clone(),
            ],
            folded: vec![gone, group.clone()],
        };
        kept = Some(Boards {
            group_by: GroupBy::Group,
            order: vec![BoardKey::NoGroup, group.clone(), folder],
            folded: vec![group],
        });
    });
    flush(&store);
    drop(store);

    assert_eq!(Some(&open(&scratch).saved().boards), kept.as_ref());
}
