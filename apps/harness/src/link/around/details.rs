use serde::Serialize;
use ts_rs::TS;

use crate::link::change::Asks;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum RunState {
    Working,
    Done,
    Failed,
    Stopped,
    Ended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum WorkKind {
    Command,
    Monitor,
    Worker,
    Process,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Work {
    pub id: String,
    pub kind: WorkKind,
    pub name: String,
    pub command: Option<String>,
    pub agent: Option<String>,
    pub state: RunState,
    pub started: u64,
    pub ended: Option<u64>,
    pub until: Option<u64>,
    pub is_stopping: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SubAgent {
    pub id: String,
    pub name: String,
    pub about: Option<String>,
    pub state: RunState,
    pub started: u64,
    pub ended: Option<u64>,
    pub context: Option<u64>,
    pub doing: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StartedBy {
    pub thread: Option<u64>,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NotesOf {
    pub group: u64,
    pub name: String,
    pub has_notes: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Web {
    pub site: String,
    pub url: String,
    pub is_github: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Repo {
    pub branch: String,
    pub files: usize,
    pub added: usize,
    pub removed: usize,
    pub opens_git: bool,
    pub web: Option<Web>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub used: u64,
    pub size: u64,
    pub compacts_at: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PinKind {
    Page,
    Note,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PinnedItem {
    pub kind: PinKind,
    pub name: String,
    pub updated: u64,
    pub entry: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Details {
    pub agent: String,
    pub path: String,
    pub started_by: Option<StartedBy>,
    pub notes: Option<NotesOf>,
    pub is_settled: bool,
    pub has_symbols: bool,
    pub pins: Vec<PinnedItem>,
    pub repo: Option<Repo>,
    pub usage: Option<Usage>,
    pub sub_agents: Vec<SubAgent>,
    pub background: Vec<Work>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RunFoot {
    pub has_reported: bool,
    pub asks: Option<Asks>,
    pub request: Option<u64>,
}
