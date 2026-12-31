use std::path::PathBuf;

use serde::Deserialize;

use crate::store::conversation::content::StoredDiff;
use crate::store::conversation::convert::into_each;
use crate::store::conversation::worker_run::{
    self, StoredFileFate, StoredRunItem, StoredRunProgress, StoredWorkerState,
};

#[derive(Deserialize)]
pub struct StoredWorkerRun {
    pub id: Option<String>,
    pub name: String,
    pub script: Option<String>,
    pub state: StoredWorkerState,
    pub started: Option<u64>,
    pub ms: Option<u64>,
    pub progress: Option<StoredRunProgress>,
    pub result: Option<String>,
    pub error: Option<String>,
    pub items: Vec<StoredRunItem>,
    pub left_out: u64,
    pub changes: Option<StoredRunChanges>,
}

#[derive(Deserialize)]
pub struct StoredRunChanges {
    pub files: Vec<StoredRunFile>,
    pub left_out: u64,
    pub problem: Option<String>,
}

#[derive(Deserialize)]
pub struct StoredRunFile {
    pub path: PathBuf,
    pub what: StoredFileFate,
    pub diff: Option<StoredDiff>,
}

impl From<StoredWorkerRun> for worker_run::StoredWorkerRun {
    fn from(old: StoredWorkerRun) -> Self {
        Self {
            id: old.id,
            name: old.name,
            script: old.script,
            state: old.state,
            started: old.started,
            ms: old.ms,
            progress: old.progress,
            result: old.result,
            error: old.error,
            items: old.items,
            left_out: old.left_out,
            changes: old.changes.map(Into::into),
        }
    }
}

impl From<StoredRunChanges> for worker_run::StoredRunChanges {
    fn from(old: StoredRunChanges) -> Self {
        Self {
            files: into_each(old.files),
            left_out: old.left_out,
            problem: old.problem,
        }
    }
}

impl From<StoredRunFile> for worker_run::StoredRunFile {
    fn from(old: StoredRunFile) -> Self {
        Self {
            path: old.path,
            what: old.what,
            diff: old.diff,
            withheld: None,
        }
    }
}
