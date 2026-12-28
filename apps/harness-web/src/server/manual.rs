use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::event::{
    PlanStep, Question, SessionFailure, StopReason, ToolContent, ToolInput, ToolKind,
};
use crate::thread::ThreadId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Speed {
    Slow,
    Real,
    Fast,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Control {
    Next,
    Continue,
    TakeOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Finish {
    Completed,
    Failed,
    Later,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HandTool {
    pub title: String,
    pub kind: ToolKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub input: Vec<ToolInput>,
    pub before: Vec<ToolContent>,
    pub after: Vec<ToolContent>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Use {
    pub tool: HandTool,
    pub finish: Finish,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum Act {
    Say {
        text: String,
    },
    Think {
        text: String,
    },
    Tool(Use),
    Ask(Use),
    ToolDone {
        id: String,
        outcome: Finish,
        output: String,
    },
    Question {
        questions: Vec<Question>,
    },
    Plan {
        steps: Vec<PlanStep>,
    },
    Withdraw {
        id: String,
    },
    End {
        reason: StopReason,
    },
    Fail {
        failure: SessionFailure,
    },
    Exit {},
    Page {
        title: String,
        html: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        file: Option<String>,
    },
    ChangeFile {
        file: String,
        html: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Group {
    Replies,
    Tools,
    Requests,
    Failures,
    Threads,
    Saved,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ScenarioInfo {
    pub name: String,
    pub about: String,
    pub group: Group,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TurnEnd {
    EndTurn,
    MaxTokens,
    MaxTurnRequests,
    Refusal,
    Cancelled,
    SignIn,
    Failed,
    Crashed,
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Heard {
    Message {
        text: String,
        #[serde(default)]
        images: u32,
        #[serde(default)]
        steered: bool,
    },
    Answer {
        asked: String,
        choice: String,
    },
    Reply {
        asked: String,
        answers: Option<Vec<String>>,
    },
    Option {
        name: String,
        value: String,
    },
    Stop {},
    Ended {
        how: TurnEnd,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct OpenTool {
    pub id: String,
    pub title: String,
    pub output: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct OpenRequest {
    pub id: String,
    pub title: String,
    pub asked: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualState {
    pub in_turn: bool,
    pub scenario: Option<String>,
    pub paused: bool,
    pub living: bool,
    pub can_save: bool,
    pub tools: Vec<OpenTool>,
    pub requests: Vec<OpenRequest>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct HeardNow {
    pub what: Option<Heard>,
    pub state: ManualState,
}

#[derive(Clone, Debug)]
pub enum ManualEvent {
    Ready,
    Started(ThreadId),
    Heard { thread: ThreadId, now: HeardNow },
    Scenarios(Vec<ScenarioInfo>),
    Saved(Vec<ScenarioInfo>),
    SaveRefused(String),
    Refused { thread: ThreadId, problem: String },
    Lost,
}
