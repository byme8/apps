use std::path::PathBuf;

use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct RunPatch {
    pub id: Option<String>,
    pub name: Option<String>,
    pub script: Option<String>,
    #[serde(default)]
    pub events: Vec<RunEvent>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RunEvent {
    pub at: u64,
    #[serde(flatten)]
    pub what: Happening,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RunEnd {
    Ok,
    Failed,
    Stopped,
    Refused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FileFate {
    Changed,
    Made,
    Deleted,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TouchedFile {
    pub path: PathBuf,
    pub what: FileFate,
    pub old: Option<String>,
    pub new: Option<String>,
    pub withheld: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type")]
pub enum Happening {
    #[serde(rename = "step.start")]
    StepStart {
        step: u32,
        parent: u32,
        name: String,
    },
    #[serde(rename = "step.end")]
    StepEnd {
        step: u32,
        ok: bool,
        ms: u64,
        error: Option<String>,
    },
    #[serde(rename = "progress")]
    Progress {
        step: u32,
        done: Option<f64>,
        total: Option<f64>,
        label: Option<String>,
    },
    #[serde(rename = "log")]
    Log { step: u32, text: String },
    #[serde(rename = "command.start")]
    CommandStart {
        command: u32,
        parent: u32,
        text: String,
    },
    #[serde(rename = "command.line")]
    CommandLine { command: u32, line: String },
    #[serde(rename = "command.end")]
    CommandEnd {
        command: u32,
        code: i64,
        ms: u64,
        characters: u64,
    },
    #[serde(rename = "refused")]
    Refused {
        parent: u32,
        what: String,
        reason: String,
    },
    #[serde(rename = "changed", rename_all = "camelCase")]
    Changed {
        files: Vec<TouchedFile>,
        #[serde(default)]
        left_out: u64,
        problem: Option<String>,
    },
    #[serde(rename = "end")]
    End {
        state: RunEnd,
        ms: u64,
        result: Option<String>,
        error: Option<String>,
    },
    #[serde(other)]
    Unknown,
}
