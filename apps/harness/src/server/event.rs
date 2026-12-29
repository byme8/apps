use serde::{Deserialize, Serialize};

pub use super::lookup::LookUp;
pub use super::tool::{
    Choice, FileDiff, PermissionRequest, Question, QuestionChoice, QuestionRequest, ToolContent,
    ToolInput, ToolKind, ToolPatch, ToolStatus,
};

use super::harness_call::HarnessCall;
use super::manual::ManualEvent;
use super::small::SmallFailure;
use crate::harness::Harness;
use crate::thread::ThreadId;
use crate::thread::message::MessageId;
use crate::thread::sub_agents::SubAgent;
use crate::thread::sub_agents::run::Step;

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
    HarnessCall {
        call: u64,
        what: HarnessCall,
    },
    Background {
        working: bool,
    },
    SubAgents {
        list: Vec<SubAgent>,
    },
    SubAgentStep {
        id: String,
        step: Step,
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
    Compacted {
        id: String,
        automatic: bool,
        before: usize,
    },
    Summary {
        id: String,
        text: String,
    },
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
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub used: u64,
    pub size: u64,
    pub compacts_at: Option<u64>,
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
    #[serde(default)]
    pub efforts: Option<Vec<String>>,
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
