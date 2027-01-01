use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::worker::WorkerRun;
use crate::link::around::cited::{Citation, Topic};
use crate::link::around::together::Writer;
use crate::link::compose::message_box::KeptImage;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Voice {
    User,
    Agent,
    Thought,
    Note,
    Fork,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Receipt {
    Waiting,
    Delivered,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ToolKind {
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
    LookUp,
    Thread,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    Running,
    Done,
    Failed,
    Declined,
    Rejected,
    Withdrawn,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Asks {
    Permission,
    Question,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    pub added: u32,
    pub removed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum StepProgress {
    Pending,
    InProgress,
    Completed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub text: String,
    pub progress: StepProgress,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Row {
    Text {
        voice: Voice,
        text: String,
        images: Vec<KeptImage>,
        from: Option<Writer>,
        cited: Vec<Citation>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        receipt: Option<Receipt>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        at: Option<u64>,
    },
    Notes {
        line: String,
        text: String,
    },
    Compaction {
        line: String,
        summary: Option<String>,
    },
    Context {
        line: String,
        topics: Vec<Topic>,
    },
    Tool {
        tool: ToolKind,
        title: String,
        path: Option<String>,
        file: Option<String>,
        counts: Option<Counts>,
        outcome: Outcome,
        asks: Option<Asks>,
        thread: Option<u64>,
        opens: Option<String>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        #[ts(as = "Option<Vec<KeptImage>>", optional)]
        images: Vec<KeptImage>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        run: Option<Box<WorkerRun>>,
    },
    Plan {
        steps: Vec<Step>,
    },
    Page {
        title: String,
        height: u32,
        address: Option<String>,
        source: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub key: u64,
    pub row: Row,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    pub first: u64,
    pub last: u64,
    pub text: String,
    pub tool: ToolKind,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Shape {
    pub runs: Vec<Run>,
    pub ends: Vec<u64>,
}
