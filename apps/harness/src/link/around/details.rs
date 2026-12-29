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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Details {
    pub agent: String,
    pub path: String,
    pub started_by: Option<StartedBy>,
    pub notes: Option<NotesOf>,
    pub is_settled: bool,
    pub repo: Option<Repo>,
    pub usage: Option<Usage>,
    pub sub_agents: Vec<SubAgent>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RunFoot {
    pub has_reported: bool,
    pub asks: Option<Asks>,
    pub request: Option<u64>,
}
