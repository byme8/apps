use std::path::PathBuf;

use rust_database::Entity;
use serde::{Deserialize, Serialize};

use crate::store::conversation::StoredSender;
use crate::store::list::entities::{
    self, Pick, StoredLevel, StoredNotesSeen, StoredPlacedBy, StoredStanding, StoredUnsent,
};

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
    pub parent: Option<u64>,
    pub creator: Option<StoredSender>,
    pub folded: bool,
    pub aside: bool,
    pub halted: bool,
    pub has_given_title: bool,
    pub notes_seen: Option<StoredNotesSeen>,
    pub mode_due: Option<StoredLevel>,
    pub standing: StoredStanding,
    pub line: String,
    pub since: u64,
    pub progress: String,
    pub is_risky: bool,
    pub placed_by: Option<StoredPlacedBy>,
    pub is_cut_off: bool,
    pub has_talked: bool,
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
            parent: old.parent,
            creator: old.creator,
            folded: old.folded,
            aside: old.aside,
            halted: old.halted,
            has_given_title: old.has_given_title,
            notes_seen: old.notes_seen,
            mode_due: old.mode_due,
            standing: old.standing,
            line: old.line,
            since: old.since,
            progress: old.progress,
            is_risky: old.is_risky,
            placed_by: old.placed_by,
            is_cut_off: old.is_cut_off,
            has_talked: old.has_talked,
            task: None,
            briefing: None,
        }
    }
}
