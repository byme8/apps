use std::path::PathBuf;

use rust_database::Entity;
use serde::{Deserialize, Serialize};

use super::{AGENT, FOLDER, no_older};
use crate::store::list::entities::{Pick, PickedValue, StoredSendMode, StoredUnsent};
use crate::store::list::older::StoredTab;

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "app", version = 3, upgrade = no_older)]
pub struct App {
    next: u64,
    last_harness: Option<String>,
    send_modes: Vec<StoredSendMode>,
    sidebar_width: Option<f32>,
    collapsed_folders: Vec<PathBuf>,
    tabs: Vec<StoredTab>,
    active_tab: Option<u64>,
    must_shrink: bool,
    hides_details: bool,
    folders: Vec<PathBuf>,
    folder_filter: Vec<PathBuf>,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "groups")]
pub struct Group {
    name: String,
    collapsed: bool,
    place: u32,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "threads")]
pub struct Thread {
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
}

pub fn app() -> App {
    let tab = |thread, pinned| StoredTab {
        thread,
        pinned,
        preview: false,
    };
    App {
        next: 9,
        last_harness: Some(AGENT.to_string()),
        send_modes: vec![StoredSendMode {
            harness: AGENT.to_string(),
            steers: true,
        }],
        sidebar_width: Some(300.0),
        collapsed_folders: vec![PathBuf::from("/work/closed")],
        tabs: vec![tab(4, true), tab(3, false)],
        active_tab: Some(3),
        must_shrink: false,
        hides_details: true,
        folders: vec![PathBuf::from("/work/added")],
        folder_filter: vec![PathBuf::from(FOLDER)],
    }
}

pub fn group() -> Group {
    Group {
        name: "Release".to_string(),
        collapsed: true,
        place: 0,
    }
}

pub fn thread(title: &str, group: Option<u64>) -> Thread {
    let unsent = serde_json::json!({
        "text": "half a thought",
        "queue": [{ "text": "and then this" }],
    });
    Thread {
        harness: AGENT.to_string(),
        folder: PathBuf::from(FOLDER),
        title: Some(title.to_string()),
        group,
        picks: vec![Pick {
            harness: AGENT.to_string(),
            option: "mode".to_string(),
            value: PickedValue::Choice("plan".to_string()),
        }],
        unsent: StoredUnsent::Inline(unsent.to_string()),
        started: true,
        settled: true,
        unseen: true,
        created: 11,
        used: 12,
        last: 3,
        removed: false,
        left_files: Vec::new(),
    }
}
