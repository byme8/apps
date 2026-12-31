use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum WorkerState {
    Asked,
    Running,
    Ok,
    Failed,
    Stopped,
    Refused,
    Lost,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkerProgress {
    pub done: f64,
    pub total: f64,
    pub label: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkerStepEnd {
    pub ok: bool,
    pub ms: u64,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkerCommandEnd {
    #[ts(type = "number")]
    pub code: i64,
    pub ms: u64,
    pub characters: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum WorkerItem {
    Step {
        number: u32,
        parent: u32,
        name: String,
        started: u64,
        progress: Option<WorkerProgress>,
        ended: Option<WorkerStepEnd>,
    },
    Command {
        number: u32,
        parent: u32,
        text: String,
        started: u64,
        line: Option<String>,
        ended: Option<WorkerCommandEnd>,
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

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkerRun {
    pub name: String,
    pub state: WorkerState,
    pub started: Option<u64>,
    pub ms: Option<u64>,
    pub progress: Option<WorkerProgress>,
    pub result: Option<String>,
    pub error: Option<String>,
    pub items: Vec<WorkerItem>,
    pub left_out: u64,
    pub changes: Option<WorkerChanges>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum WorkerFileFate {
    Changed,
    Made,
    Deleted,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkerFile {
    pub path: String,
    pub shown: String,
    pub what: WorkerFileFate,
    pub has_diff: bool,
    pub withheld: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkerChanges {
    pub files: Vec<WorkerFile>,
    pub left_out: u64,
    pub problem: Option<String>,
}
