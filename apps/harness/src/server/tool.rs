use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::event::RunPatch;
use crate::thread::ThreadId;
use crate::thread::message::ImageFile;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ToolPatch {
    pub id: String,
    pub title: Option<String>,
    pub kind: Option<ToolKind>,
    pub status: Option<ToolStatus>,
    pub content: Option<Vec<ToolContent>>,
    pub paths: Option<Vec<PathBuf>>,
    pub input: Option<Vec<ToolInput>>,
    pub thread: Option<ThreadId>,
    #[serde(default)]
    pub images: Vec<String>,
    pub run: Option<Box<RunPatch>>,
    #[serde(skip)]
    pub kept: Option<Vec<ImageFile>>,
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
    LookUp,
    Thread,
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
