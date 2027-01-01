use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::harness::Icon;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Worth {
    Choice { value: String },
    Switch { is_on: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Role {
    Model,
    Effort,
    Fast,
    Mode,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Level {
    pub value: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LevelGroup {
    pub name: Option<String>,
    pub levels: Vec<Level>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentOption {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub role: Role,
    pub worth: Option<Worth>,
    pub is_due: bool,
    pub running: Option<String>,
    pub groups: Vec<LevelGroup>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentLook {
    pub name: String,
    pub colour: String,
    pub icon: Option<Icon>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OtherAgent {
    pub id: String,
    pub look: AgentLook,
    pub models: Vec<LevelGroup>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Options {
    pub model: String,
    pub effort: Option<String>,
    pub about: Vec<String>,
    pub blocked: Option<String>,
    pub agent: String,
    pub look: AgentLook,
    pub shows_own: bool,
    pub own: Vec<AgentOption>,
    pub others: Vec<OtherAgent>,
}
