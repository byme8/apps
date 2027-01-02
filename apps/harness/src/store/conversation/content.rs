use std::path::PathBuf;

use rust_database::Layout;
use serde::{Deserialize, Serialize};

use super::worker_run::StoredWorkerRun;

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum StoredContent {
    User {
        delivery: StoredDelivery,
        message: Option<String>,
        is_steered: bool,
        from: Option<StoredSender>,
        how: Option<StoredHow>,
    },
    Said {
        by: StoredSpeaker,
        message_id: Option<String>,
    },
    Tool {
        id: String,
        title: String,
        kind: StoredToolKind,
        progress: StoredProgress,
        body: Body,
        thread: Option<u64>,
    },
    Plan(Vec<StoredStep>),
    Page {
        title: String,
        height: u32,
        source: Option<PathBuf>,
    },
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredSender {
    pub thread: u64,
    pub title: String,
}

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredHow {
    Investigate,
    Do,
}

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredDelivery {
    Waiting,
    Steered,
    Delivered,
}

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredSpeaker {
    Agent,
    Thought,
    Note,
    Break,
    Context,
    Notes,
    Fork,
    Compaction,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Body {
    Inline(StoredToolBody),
    Pieces { generation: u32 },
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredToolBody {
    pub content: Vec<StoredToolContent>,
    pub paths: Vec<PathBuf>,
    pub input: Vec<StoredInput>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum StoredToolContent {
    Text(String),
    Diff(StoredDiff),
    Other(String),
    Run(StoredWorkerRun),
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredDiff {
    pub path: PathBuf,
    pub old: Option<String>,
    pub new: String,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum StoredInput {
    Command(String),
    Fields(String),
}

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredToolKind {
    Read,
    Edit,
    Delete,
    Move,
    Search,
    Execute,
    Think,
    Fetch,
    SwitchMode,
    Question,
    Other,
    LookUp,
    Thread,
}

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredProgress {
    Unfinished,
    Done,
    Declined,
    Rejected,
    Withdrawn,
    Failed,
    Cancelled,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredStep {
    pub text: String,
    pub progress: StoredStepProgress,
}

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredStepProgress {
    Pending,
    InProgress,
    Completed,
}
