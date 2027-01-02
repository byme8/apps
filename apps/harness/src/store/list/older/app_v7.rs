use std::path::PathBuf;

use rust_database::Entity;
use serde::{Deserialize, Serialize};

use crate::store::list::entities::{
    self, StoredApparatus, StoredBoards, StoredMode, StoredSendMode,
};

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "app")]
pub struct StoredApp {
    pub next: u64,
    pub last_harness: Option<String>,
    pub send_modes: Vec<StoredSendMode>,
    pub sidebar_width: Option<f32>,
    pub collapsed_folders: Vec<PathBuf>,
    pub open: Option<u64>,
    pub must_shrink: bool,
    pub hides_details: bool,
    pub folders: Vec<PathBuf>,
    pub folder_filter: Vec<PathBuf>,
    pub default_modes: Vec<StoredMode>,
    pub side_panel_width: Option<u32>,
    pub symbol_folders: Vec<PathBuf>,
    pub apparatus: StoredApparatus,
}

impl From<StoredApp> for entities::StoredApp {
    fn from(old: StoredApp) -> Self {
        Self {
            next: old.next,
            last_harness: old.last_harness,
            send_modes: old.send_modes,
            sidebar_width: old.sidebar_width,
            collapsed_folders: old.collapsed_folders,
            open: old.open,
            must_shrink: old.must_shrink,
            hides_details: old.hides_details,
            folders: old.folders,
            folder_filter: old.folder_filter,
            default_modes: old.default_modes,
            side_panel_width: old.side_panel_width,
            symbol_folders: old.symbol_folders,
            apparatus: old.apparatus,
            boards: StoredBoards::default(),
            is_returned: false,
        }
    }
}
