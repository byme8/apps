use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::state_file::{self, Loaded};

pub const FILE_NAME: &str = "sidebar.yaml";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SidebarState {
    pub repositories_open: bool,
    pub branches_open: bool,
    pub work_open: bool,
    pub repositories_height: Option<f32>,
    pub branches_share: Option<f32>,
    pub branches_share_without_repositories: Option<f32>,
}

impl Default for SidebarState {
    fn default() -> Self {
        SidebarState {
            repositories_open: true,
            branches_open: true,
            work_open: true,
            repositories_height: None,
            branches_share: None,
            branches_share_without_repositories: None,
        }
    }
}

pub fn parse(text: &str) -> Option<SidebarState> {
    serde_yaml_ng::from_str::<Option<SidebarState>>(text)
        .ok()
        .map(Option::unwrap_or_default)
}

pub fn load(dir: &Path) -> io::Result<Loaded<SidebarState>> {
    state_file::read(&dir.join(FILE_NAME), parse)
}

pub fn save(dir: &Path, state: &SidebarState) -> io::Result<()> {
    let text = serde_yaml_ng::to_string(state).map_err(io::Error::other)?;
    state_file::write(&dir.join(FILE_NAME), &text)
}
