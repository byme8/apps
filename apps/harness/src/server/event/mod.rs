mod options;
mod own_turn;
mod plan;
mod run;

use serde::{Deserialize, Serialize};

pub use super::lookup::LookUp;
pub use super::tool::{
    Choice, FileDiff, PermissionRequest, Question, QuestionChoice, QuestionRequest, ToolContent,
    ToolInput, ToolKind, ToolPatch, ToolStatus,
};
pub use options::{ConfigOption, NamedValue, OptionValue, ValueGroup};
pub use own_turn::OwnTurn;
pub use plan::{PlanStep, StepProgress};
pub use run::{FileFate, Happening, RunEnd, RunEvent, RunPatch, TouchedFile};

use super::harness_call::HarnessCall;
use super::manual::ManualEvent;
use super::small::SmallFailure;
use super::work::{ShellLook, Task};
use crate::guard::told::{EndedShell, Survivor};
use crate::harness::Harness;
use crate::limits::{LimitWindow, Limits, LimitsProblem};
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
    Sorted {
        thread: ThreadId,
        request: u64,
        outcome: Result<serde_json::Value, SmallFailure>,
    },
    Ended {
        thread: ThreadId,
    },
    Limits {
        harness: String,
        outcome: Result<Limits, LimitsProblem>,
    },
    Offer {
        harness: String,
        options: Vec<ConfigOption>,
    },
    TaskKept {
        thread: ThreadId,
        task: String,
    },
    Processes(Vec<Survivor>),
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
    OwnTurn(OwnTurn),
    SubAgents {
        list: Vec<SubAgent>,
    },
    SubAgentStep {
        id: String,
        step: Step,
    },
    Tasks {
        list: Vec<Task>,
    },
    Process {
        pid: i32,
        look: ShellLook,
    },
    RunShells {
        shells: Vec<EndedShell>,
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
    Read {
        message: MessageId,
    },
    Mark {
        mark: String,
    },
    Title {
        title: String,
    },
    Usage(Usage),
    Limits {
        windows: Vec<LimitWindow>,
    },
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
    pub cache_seconds: Option<u64>,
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
    #[serde(default)]
    pub is_output: bool,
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
