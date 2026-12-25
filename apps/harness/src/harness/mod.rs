pub mod names;

use std::path::PathBuf;

use serde::Deserialize;

use crate::server::runtime::Survey;

pub const NEW_FOLDER: &str =
    "If the installer added a folder to your PATH, start Harness again so that it is searched.";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Harness {
    pub id: String,
    pub name: String,
    pub install_command: String,
    pub sign_in_command: String,
    pub min_version: String,
    pub steering: bool,
    pub images: bool,
    pub small_room: Option<usize>,
    pub state: HarnessState,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum HarnessState {
    Ready { path: PathBuf, version: String },
    Missing,
    TooOld { path: PathBuf, version: String },
    Unusable { path: PathBuf, reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotReady {
    RuntimeMissing(Survey),
    CliMissing,
    CliUnusable { program: PathBuf, reason: String },
    CliTooOld { found: String },
}

impl Harness {
    pub fn is_ready(&self) -> bool {
        matches!(self.state, HarnessState::Ready { .. })
    }

    pub fn problem(&self) -> Option<NotReady> {
        match self.state.clone() {
            HarnessState::Ready { .. } => None,
            HarnessState::Missing => Some(NotReady::CliMissing),
            HarnessState::TooOld { version, .. } => Some(NotReady::CliTooOld { found: version }),
            HarnessState::Unusable { path, reason } => Some(NotReady::CliUnusable {
                program: path,
                reason,
            }),
        }
    }
}
