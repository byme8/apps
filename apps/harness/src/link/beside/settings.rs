use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::devices::{Devices, DevicesAct};
use crate::link::change::Appearance;

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SettingsAct {
    CheckAgain,
    DefaultMode {
        harness: String,
        mode: Option<String>,
    },
    Appearance {
        appearance: Appearance,
    },
    Devices {
        act: DevicesAct,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub chosen: Appearance,
    pub is_forced: bool,
    pub problem: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Program {
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    pub state: String,
    pub is_trouble: bool,
    pub paths: Vec<String>,
    pub sentence: Option<String>,
    pub command: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModeChoice {
    pub mode: Option<String>,
    pub name: String,
    pub tooltip: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModeRow {
    pub harness: String,
    pub name: String,
    pub value: String,
    pub chosen: Option<String>,
    pub about: String,
    pub by_agent: String,
    pub never_asks: bool,
    pub choices: Vec<ModeChoice>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub devices: Devices,
    pub appearance: Theme,
    pub modes: Vec<ModeRow>,
    pub no_modes: Option<String>,
    pub server: Program,
    pub harnesses: Vec<Program>,
    pub no_harnesses: Option<String>,
    pub is_checking: bool,
    pub hint: Option<String>,
}
