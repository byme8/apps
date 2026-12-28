use std::path::PathBuf;

use rust_database::{Entity, Layout};
use serde::{Deserialize, Serialize};

use super::super::{AGENT, FOLDER, no_older};
use super::conversation::Sender;

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "app", version = 4, upgrade = no_older)]
pub struct App {
    next: u64,
    last_harness: Option<String>,
    send_modes: Vec<SendMode>,
    sidebar_width: Option<f32>,
    collapsed_folders: Vec<PathBuf>,
    open: Option<u64>,
    must_shrink: bool,
    hides_details: bool,
    folders: Vec<PathBuf>,
    folder_filter: Vec<PathBuf>,
    default_modes: Vec<Mode>,
}

#[derive(Layout, Serialize, Deserialize)]
struct Mode {
    harness: String,
    mode: String,
}

#[derive(Layout, Serialize, Deserialize)]
struct SendMode {
    harness: String,
    steers: bool,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "groups", version = 2, upgrade = no_older)]
pub struct Group {
    name: String,
    collapsed: bool,
    place: u32,
    notes: String,
    revision: u64,
    notes_by: Option<Sender>,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "threads", version = 2, upgrade = no_older)]
pub struct Thread {
    harness: String,
    folder: PathBuf,
    title: Option<String>,
    group: Option<u64>,
    picks: Vec<Pick>,
    unsent: Unsent,
    started: bool,
    settled: bool,
    unseen: bool,
    created: u64,
    used: u64,
    last: u64,
    removed: bool,
    left_files: Vec<String>,
    parent: Option<u64>,
    creator: Option<Sender>,
    folded: bool,
    aside: bool,
    halted: bool,
    has_given_title: bool,
    notes_seen: Option<NotesSeen>,
}

#[derive(Layout, Serialize, Deserialize)]
struct NotesSeen {
    group: u64,
    revision: u64,
}

#[derive(Layout, Serialize, Deserialize)]
struct Pick {
    harness: String,
    option: String,
    value: PickedValue,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum PickedValue {
    Choice(String),
    Switch(bool),
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum Unsent {
    Nothing,
    Inline(String),
    Pieces { generation: u32 },
}

pub fn app() -> App {
    App {
        next: 9,
        last_harness: Some(AGENT.to_string()),
        send_modes: vec![SendMode {
            harness: AGENT.to_string(),
            steers: true,
        }],
        sidebar_width: Some(300.0),
        collapsed_folders: vec![PathBuf::from("/work/closed")],
        open: Some(4),
        must_shrink: false,
        hides_details: true,
        folders: vec![PathBuf::from("/work/added")],
        folder_filter: vec![PathBuf::from(FOLDER)],
        default_modes: vec![Mode {
            harness: AGENT.to_string(),
            mode: "plan".to_string(),
        }],
    }
}

pub fn group() -> Group {
    Group {
        name: "Release".to_string(),
        collapsed: true,
        place: 0,
        notes: "Freeze on Friday".to_string(),
        revision: 5,
        notes_by: Some(Sender::of(3, "Exporter")),
    }
}

pub fn thread(title: &str, parent: Option<u64>) -> Thread {
    let unsent = serde_json::json!({
        "text": "half a thought",
        "images": ["3-2.png"],
        "queue": [{ "text": "and then this" }],
    });
    Thread {
        harness: AGENT.to_string(),
        folder: PathBuf::from(FOLDER),
        title: Some(title.to_string()),
        group: Some(7),
        picks: vec![Pick {
            harness: AGENT.to_string(),
            option: "mode".to_string(),
            value: PickedValue::Choice("plan".to_string()),
        }],
        unsent: Unsent::Inline(unsent.to_string()),
        started: true,
        settled: false,
        unseen: true,
        created: 11,
        used: 12,
        last: 7,
        removed: false,
        left_files: Vec::new(),
        parent,
        creator: parent.map(|parent| Sender::of(parent, "Exporter")),
        folded: true,
        aside: false,
        halted: true,
        has_given_title: true,
        notes_seen: Some(NotesSeen {
            group: 7,
            revision: 5,
        }),
    }
}
