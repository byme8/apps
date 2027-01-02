use std::path::PathBuf;

use rust_database::Entity;
use serde::{Deserialize, Serialize};

use crate::store::list::entities::{self, Pick, StoredStanding, StoredUnsent};

#[derive(Entity, Serialize, Deserialize)]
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

impl From<StoredThread> for entities::StoredThread {
    fn from(old: StoredThread) -> Self {
        Self {
            harness: old.harness,
            folder: old.folder,
            title: old.title,
            group: old.group,
            picks: old.picks,
            unsent: old.unsent,
            started: old.started,
            settled: old.settled,
            unseen: old.unseen,
            created: old.created,
            used: old.used,
            last: old.last,
            removed: old.removed,
            left_files: old.left_files,
            parent: None,
            creator: None,
            folded: false,
            aside: false,
            halted: false,
            has_given_title: false,
            notes_seen: None,
            mode_due: None,
            standing: StoredStanding::Reply,
            line: String::new(),
            since: old.used,
            progress: String::new(),
            is_risky: false,
            placed_by: None,
            is_cut_off: false,
            has_talked: old.last > 0,
            task: None,
            briefing: None,
        }
    }
}
