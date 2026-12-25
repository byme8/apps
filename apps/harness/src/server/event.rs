use serde::{Deserialize, Serialize};

pub use super::lookup::LookUp;
pub use super::tool::{FileDiff, ToolContent, ToolInput, ToolKind, ToolPatch, ToolStatus};

use super::manual::ManualEvent;
use super::small::SmallFailure;
use crate::harness::Harness;
use crate::thread::ThreadId;
use crate::thread::message::MessageId;

#[derive(Clone, Debug)]
pub enum Event {
    Harnesses(Vec<Harness>),
    Opening {
        thread: ThreadId,
    },
    Opened {
        thread: ThreadId,
        opened: Opened,
    },
    Taken {
        thread: ThreadId,
        message: MessageId,
    },
    SteerRefused {
        thread: ThreadId,
        message: MessageId,
        problem: Option<String>,
    },
    Update {
        thread: ThreadId,
        update: Update,
    },
    OptionAnswered {
        thread: ThreadId,
        option: String,
        outcome: Result<Vec<ConfigOption>, String>,
    },
    RequestAnswered {
        thread: ThreadId,
        request: u64,
        refused: Option<Refused>,
    },
    SmallAnswered {
        thread: ThreadId,
        request: u64,
        outcome: Result<serde_json::Value, SmallFailure>,
    },
    Ended {
        thread: ThreadId,
    },
    Manual(ManualEvent),
    Closed {
        reason: Failure,
    },
}

#[derive(Clone, Debug, Deserialize)]
pub struct Opened {
    pub session: String,
    pub options: Vec<ConfigOption>,
    #[serde(default)]
    pub mark: Option<String>,
    #[serde(default)]
    pub read: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "event", content = "data", rename_all = "camelCase")]
pub enum Update {
    Text(Chunk),
    Thought(Chunk),
    Tool(ToolPatch),
    Permission(PermissionRequest),
    PermissionClosed {
        request: u64,
    },
    Question(QuestionRequest),
    QuestionClosed {
        request: u64,
    },
    LookUp {
        lookup: u64,
        what: LookUp,
    },
    Plan(Vec<PlanStep>),
    Options(Vec<ConfigOption>),
    TurnEnded {
        reason: StopReason,
        #[serde(default)]
        unread: Vec<MessageId>,
        #[serde(default)]
        continues: bool,
    },
    Mark {
        mark: String,
    },
    Title {
        title: String,
    },
    Usage(Usage),
    Commands(Vec<AgentCommand>),
    Session {
        session: String,
    },
    Failed {
        #[serde(flatten)]
        failure: SessionFailure,
        #[serde(default)]
        unread: Option<Vec<MessageId>>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct Usage {
    pub used: u64,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct AgentCommand {
    pub name: String,
    pub description: String,
    pub hint: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Chunk {
    pub message_id: Option<String>,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PermissionRequest {
    pub request: u64,
    pub tool: ToolPatch,
    pub choices: Vec<Choice>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Choice {
    pub id: String,
    pub name: String,
    pub allows: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct QuestionRequest {
    pub request: u64,
    pub tool: ToolPatch,
    pub questions: Vec<Question>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub header: String,
    pub text: String,
    pub multiple: bool,
    pub choices: Vec<QuestionChoice>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionChoice {
    pub label: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanStep {
    pub text: String,
    pub progress: StepProgress,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StepProgress {
    Pending,
    InProgress,
    Completed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OptionValue {
    Choice(String),
    Switch(bool),
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ConfigOption {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub value: Option<OptionValue>,
    pub groups: Vec<ValueGroup>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ValueGroup {
    pub name: Option<String>,
    pub values: Vec<NamedValue>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct NamedValue {
    pub value: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StopReason {
    EndTurn,
    MaxTokens,
    MaxTurnRequests,
    Refusal,
    Cancelled,
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FailureKind {
    SignIn,
    Agent,
    Folder,
    Gone,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionFailure {
    pub kind: FailureKind,
    pub message: String,
    pub detail: String,
    pub session_ended: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub message: String,
    pub still_open: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub message: String,
    pub stderr: String,
}
