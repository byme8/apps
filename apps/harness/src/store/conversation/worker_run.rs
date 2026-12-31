mod changes;
mod turned;

use std::path::PathBuf;

use rust_database::Layout;
use serde::{Deserialize, Serialize};

use super::content::StoredDiff;
use super::convert::mirrored;
use crate::server::event::FileFate;
use crate::thread::tool_call::run::{CommandEnd, RunProgress, RunState, StepEnd};

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredWorkerState {
    Asked,
    Running,
    Ok,
    Failed,
    Stopped,
    Refused,
    Lost,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredRunProgress {
    pub done: f64,
    pub total: f64,
    pub label: Option<String>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredStepEnd {
    pub ok: bool,
    pub ms: u64,
    pub error: Option<String>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredCommandEnd {
    pub code: i64,
    pub ms: u64,
    pub characters: u64,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum StoredRunItem {
    Step {
        number: u32,
        parent: u32,
        name: String,
        started: u64,
        progress: Option<StoredRunProgress>,
        ended: Option<StoredStepEnd>,
    },
    Command {
        number: u32,
        parent: u32,
        text: String,
        started: u64,
        line: Option<String>,
        ended: Option<StoredCommandEnd>,
    },
    Log {
        parent: u32,
        at: u64,
        text: String,
    },
    Refusal {
        parent: u32,
        at: u64,
        what: String,
        reason: String,
    },
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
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

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredRunChanges {
    pub files: Vec<StoredRunFile>,
    pub left_out: u64,
    pub problem: Option<String>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredRunFile {
    pub path: PathBuf,
    pub what: StoredFileFate,
    pub diff: Option<StoredDiff>,
    pub withheld: Option<String>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredFileFate {
    Changed,
    Made,
    Deleted,
}

macro_rules! mirrored_fields {
    ($one:ident, $other:ident, $($field:ident),*) => {
        impl From<$one> for $other {
            fn from($one { $($field),* }: $one) -> Self {
                Self { $($field),* }
            }
        }

        impl From<$other> for $one {
            fn from($other { $($field),* }: $other) -> Self {
                Self { $($field),* }
            }
        }
    };
}

mirrored_fields!(RunProgress, StoredRunProgress, done, total, label);
mirrored_fields!(StepEnd, StoredStepEnd, ok, ms, error);
mirrored_fields!(CommandEnd, StoredCommandEnd, code, ms, characters);
mirrored!(FileFate, StoredFileFate, Changed, Made, Deleted);
mirrored!(
    RunState,
    StoredWorkerState,
    Asked,
    Running,
    Ok,
    Failed,
    Stopped,
    Refused,
    Lost
);
