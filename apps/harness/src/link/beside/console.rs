use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::link::change::StepProgress;
use crate::server::manual::{Control, Finish, Group, Speed};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Ending {
    EndTurn,
    TokenLimit,
    TooManyTurns,
    Refusal,
    SignIn,
    AgentError,
    Crash,
    ServerExit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Think,
    Read,
    Edit,
    Create,
    Command,
    Search,
    Fetch,
    Other,
    Question,
    Plan,
    Page,
    BlockedPage,
    PageFile,
    ChangeSource,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AskedQuestion {
    pub header: String,
    pub text: String,
    pub choices: String,
    pub is_multiple: bool,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlannedStep {
    pub text: String,
    pub progress: StepProgress,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Filled {
    pub kind: Kind,
    pub texts: Vec<String>,
    pub asks: bool,
    pub finish: Finish,
    pub questions: Vec<AskedQuestion>,
    pub steps: Vec<PlannedStep>,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ConsoleAct {
    Play {
        thread: u64,
        scenario: String,
        speed: Speed,
        hold: Option<u32>,
    },
    Say {
        thread: u64,
        text: String,
        speed: Speed,
    },
    Use {
        thread: u64,
        form: u32,
        filled: Filled,
        speed: Speed,
    },
    Finish {
        thread: u64,
        tool: String,
        has_failed: bool,
        output: String,
        speed: Speed,
    },
    TakeBack {
        thread: u64,
        request: String,
        speed: Speed,
    },
    End {
        thread: u64,
        how: Ending,
        speed: Speed,
    },
    Control {
        thread: u64,
        control: Control,
    },
    Save {
        thread: u64,
        form: u32,
        name: String,
        about: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FormField {
    pub label: String,
    pub text: String,
    pub is_long: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KindForm {
    pub kind: Kind,
    pub label: String,
    pub fields: Vec<FormField>,
    pub asks: Option<bool>,
    pub has_finish: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioRow {
    pub name: String,
    pub about: String,
    pub group: Group,
    pub try_this: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Whys {
    pub act: Option<String>,
    pub play: Option<String>,
    pub end: Option<String>,
    pub take_back: Option<String>,
    pub save: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RunningTool {
    pub id: String,
    pub title: String,
    pub output: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OpenAsk {
    pub id: String,
    pub title: String,
    pub asked: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConsoleState {
    pub thread: Option<u64>,
    pub thread_line: Option<String>,
    pub line: String,
    pub next: String,
    pub answer: Option<String>,
    pub refused: Option<String>,
    pub hint: String,
    pub is_playing: bool,
    pub is_paused: bool,
    pub why: Whys,
    pub tools: Vec<RunningTool>,
    pub requests: Vec<OpenAsk>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LogCitation {
    pub from: String,
    pub quote: String,
    pub comment: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub number: u32,
    pub at: u64,
    pub line: String,
    pub citations: Vec<LogCitation>,
    pub text: String,
    pub images: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ConsoleChange {
    Kinds {
        kinds: Vec<KindForm>,
    },
    Scenarios {
        list: Vec<ScenarioRow>,
    },
    State {
        state: Box<ConsoleState>,
    },
    Log {
        thread: Option<u64>,
        entries: Vec<LogEntry>,
    },
    Logged {
        entries: Vec<LogEntry>,
    },
    Used {
        form: u32,
        problem: Option<String>,
    },
}
