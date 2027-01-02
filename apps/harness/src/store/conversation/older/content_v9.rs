use serde::Deserialize;

use super::content_v6::StoredContent;
use crate::store::conversation::entities;
use crate::store::conversation::worker_run::StoredWorkerRun;

#[derive(Deserialize)]
pub struct StoredEntry {
    pub thread: u64,
    pub position: u64,
    pub harness: String,
    pub at: Option<u64>,
    pub content: StoredContent<StoredWorkerRun>,
}

impl From<StoredEntry> for entities::StoredEntry {
    fn from(old: StoredEntry) -> Self {
        Self {
            thread: old.thread,
            position: old.position,
            harness: old.harness,
            at: old.at,
            content: old.content.into(),
        }
    }
}
