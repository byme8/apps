use serde::Serialize;
use ts_rs::TS;

use crate::harness::Icon;
use crate::limits::{LimitWindow, LimitsProblem};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ServerNow {
    #[default]
    Starting,
    Stopped,
    Running,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LimitsReading {
    pub at: u64,
    pub plan: Option<String>,
    pub windows: Option<Vec<LimitWindow>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentLimits {
    pub id: String,
    pub name: String,
    pub colour: String,
    pub icon: Option<Icon>,
    pub is_checking: bool,
    pub problem: Option<LimitsProblem>,
    pub reading: Option<LimitsReading>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AllLimits {
    pub server: ServerNow,
    pub agents: Vec<AgentLimits>,
}
