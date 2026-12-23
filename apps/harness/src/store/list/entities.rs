use std::path::PathBuf;

use rust_database::{Entity, Layout};
use serde::{Deserialize, Serialize};

pub const GROUP: u64 = 0;
pub const APP: u64 = 1;

#[derive(Entity, Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[entity(name = "app")]
pub struct StoredApp {
    pub next: u64,
    pub last_harness: Option<String>,
    pub send_modes: Vec<StoredSendMode>,
    pub sidebar_width: Option<f32>,
    pub collapsed_folders: Vec<PathBuf>,
    pub tabs: Vec<StoredTab>,
    pub active_tab: Option<u64>,
    pub must_shrink: bool,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredSendMode {
    pub harness: String,
    pub steers: bool,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredTab {
    pub thread: u64,
    pub pinned: bool,
    pub preview: bool,
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "groups")]
pub struct StoredGroup {
    pub name: String,
    pub collapsed: bool,
    pub place: u32,
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "threads")]
pub struct StoredThread {
    pub harness: String,
    pub folder: PathBuf,
    pub title: Option<String>,
    pub group: Option<u64>,
    pub picks: Vec<Pick>,
    pub unsent: StoredUnsent,
    pub started: bool,
    pub settled: bool,
    pub unseen: bool,
    pub created: u64,
    pub used: u64,
    pub last: u64,
    pub removed: bool,
    pub left_files: Vec<String>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Pick {
    pub harness: String,
    pub option: String,
    pub value: PickedValue,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum PickedValue {
    Choice(String),
    Switch(bool),
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum StoredUnsent {
    Nothing,
    Inline(String),
    Pieces { generation: u32 },
}
