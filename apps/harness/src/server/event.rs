use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::manual::ManualEvent;
use crate::harness::Harness;
use crate::thread::ThreadId;

#[derive(Clone, Debug)]
pub enum Event {
    Harnesses(Vec<Harness>),
    Created {
        thread: ThreadId,
        session: String,
        options: Vec<ConfigOption>,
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
    Manual(ManualEvent),
    Closed {
        reason: Failure,
    },
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "event", content = "data", rename_all = "camelCase")]
pub enum Update {
    Text(Chunk),
    UserText(Chunk),
    Thought(Chunk),
    Tool(ToolPatch),
    Permission(PermissionRequest),
    PermissionClosed { request: u64 },
    Question(QuestionRequest),
    QuestionClosed { request: u64 },
    Plan(Vec<PlanStep>),
    Options(Vec<ConfigOption>),
    TurnEnded { reason: StopReason },
    Failed(SessionFailure),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Chunk {
    pub message_id: Option<String>,
    pub text: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ToolPatch {
    pub id: String,
    pub title: Option<String>,
    pub kind: Option<ToolKind>,
    pub status: Option<ToolStatus>,
    pub content: Option<Vec<ToolContent>>,
    pub paths: Option<Vec<PathBuf>>,
    pub input: Option<Vec<ToolInput>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum ToolInput {
    Command(String),
    Fields(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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
    #[default]
    #[serde(other)]
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolStatus {
    Pending,
    InProgress,
    Completed,
    Declined,
    Rejected,
    Withdrawn,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum ToolContent {
    Text(String),
    Diff(FileDiff),
    Other(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileDiff {
    pub path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old: Option<String>,
    pub new: String,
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
    pub value: OptionValue,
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
