use std::path::PathBuf;

use rust_database::{Entity, Layout, Result, decode_previous};
use serde::{Deserialize, Serialize};

pub const GROUP: u64 = 0;
pub const APP: u64 = 1;

mod v1 {
    use std::path::PathBuf;

    use rust_database::Entity;
    use serde::{Deserialize, Serialize};

    use super::{StoredSendMode, StoredTab};

    #[derive(Entity, Serialize, Deserialize)]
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
}

mod v2 {
    use std::path::PathBuf;

    use rust_database::Entity;
    use serde::{Deserialize, Serialize};

    use super::{StoredSendMode, StoredTab};

    #[derive(Entity, Serialize, Deserialize)]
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
        pub hides_details: bool,
    }
}

fn upgrade_app(version: u32, body: &[u8]) -> Result<StoredApp> {
    match version {
        1 => {
            let old: v1::StoredApp = decode_previous(body)?;
            Ok(StoredApp {
                next: old.next,
                last_harness: old.last_harness,
                send_modes: old.send_modes,
                sidebar_width: old.sidebar_width,
                collapsed_folders: old.collapsed_folders,
                tabs: old.tabs,
                active_tab: old.active_tab,
                must_shrink: old.must_shrink,
                ..StoredApp::default()
            })
        }
        2 => {
            let old: v2::StoredApp = decode_previous(body)?;
            Ok(StoredApp {
                next: old.next,
                last_harness: old.last_harness,
                send_modes: old.send_modes,
                sidebar_width: old.sidebar_width,
                collapsed_folders: old.collapsed_folders,
                tabs: old.tabs,
                active_tab: old.active_tab,
                must_shrink: old.must_shrink,
                hides_details: old.hides_details,
                ..StoredApp::default()
            })
        }
        other => Err(format!("the app record has the unknown version {other}").into()),
    }
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[entity(name = "app", version = 3, upgrade = upgrade_app)]
pub struct StoredApp {
    pub next: u64,
    pub last_harness: Option<String>,
    pub send_modes: Vec<StoredSendMode>,
    pub sidebar_width: Option<f32>,
    pub collapsed_folders: Vec<PathBuf>,
    pub tabs: Vec<StoredTab>,
    pub active_tab: Option<u64>,
    pub must_shrink: bool,
    pub hides_details: bool,
    pub folders: Vec<PathBuf>,
    pub folder_filter: Vec<PathBuf>,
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
