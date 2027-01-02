use std::path::PathBuf;

use rust_database::{Entity, Layout};
use serde::{Deserialize, Serialize};

use super::older::{upgrade_app, upgrade_group, upgrade_thread};
use crate::store::conversation::StoredSender;

pub const GROUP: u64 = 0;
pub const APP: u64 = 1;

#[derive(Entity, Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[entity(name = "app", version = 8, upgrade = upgrade_app)]
pub struct StoredApp {
    pub next: u64,
    pub last_harness: Option<String>,
    pub send_modes: Vec<StoredSendMode>,
    pub sidebar_width: Option<f32>,
    pub collapsed_folders: Vec<PathBuf>,
    pub open: Option<u64>,
    pub must_shrink: bool,
    pub hides_details: bool,
    pub folders: Vec<PathBuf>,
    pub folder_filter: Vec<PathBuf>,
    pub default_modes: Vec<StoredMode>,
    pub side_panel_width: Option<u32>,
    pub symbol_folders: Vec<PathBuf>,
    pub apparatus: StoredApparatus,
    pub boards: StoredBoards,
    pub is_returned: bool,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct StoredBoards {
    pub group_by: StoredGroupBy,
    pub order: Vec<StoredBoardKey>,
    pub folded: Vec<StoredBoardKey>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub enum StoredGroupBy {
    #[default]
    None,
    Project,
    Group,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum StoredBoardKey {
    Folder(PathBuf),
    Group(u64),
    NoGroup,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct StoredApparatus {
    pub is_on: bool,
    pub main: Option<u64>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredMode {
    pub harness: String,
    pub mode: String,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredSendMode {
    pub harness: String,
    pub steers: bool,
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "groups", version = 2, upgrade = upgrade_group)]
pub struct StoredGroup {
    pub name: String,
    pub collapsed: bool,
    pub place: u32,
    pub notes: String,
    pub revision: u64,
    pub notes_by: Option<StoredSender>,
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "threads", version = 6, upgrade = upgrade_thread)]
pub struct StoredThread {
    pub harness: String,
    pub folder: PathBuf,
    pub title: Option<String>,
    pub group: Option<u64>,
    pub picks: Vec<Pick>,
    pub unsent: StoredUnsent,
    pub started: bool,
    pub settled: bool,
    pub unseen: bool,
    pub created: u64,
    pub used: u64,
    pub last: u64,
    pub removed: bool,
    pub left_files: Vec<String>,
    pub parent: Option<u64>,
    pub creator: Option<StoredSender>,
    pub folded: bool,
    pub aside: bool,
    pub halted: bool,
    pub has_given_title: bool,
    pub notes_seen: Option<StoredNotesSeen>,
    pub mode_due: Option<StoredLevel>,
    pub standing: StoredStanding,
    pub line: String,
    pub since: u64,
    pub progress: String,
    pub is_risky: bool,
    pub placed_by: Option<StoredPlacedBy>,
    pub is_cut_off: bool,
    pub has_talked: bool,
    pub task: Option<StoredTask>,
    pub briefing: Option<StoredBriefing>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredBriefing {
    pub instructions: u64,
    pub tasks: Vec<StoredToldTask>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredToldTask {
    pub thread: u64,
    pub title: String,
    pub told: String,
    pub is_sure: bool,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredTask {
    pub after: Vec<StoredAwaited>,
    pub forked_from: Option<StoredOrigin>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredAwaited {
    pub thread: u64,
    pub title: String,
    pub is_done: bool,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredOrigin {
    pub thread: u64,
    pub title: String,
}

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredStanding {
    Waiting,
    Working,
    Reply,
    Ready,
    Decide,
    Check,
    Parked,
    Stopped,
    Failed,
    Done,
}

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredPlacedBy {
    Agent,
    Model,
    User,
}

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredLevel {
    Plan,
    Asks,
    Edits,
    Reviewed,
    Free,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredNotesSeen {
    pub group: u64,
    pub revision: u64,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Pick {
    pub harness: String,
    pub option: String,
    pub value: PickedValue,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum PickedValue {
    Choice(String),
    Switch(bool),
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum StoredUnsent {
    Nothing,
    Inline(String),
    Pieces { generation: u32 },
}
