use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AtBoard {
    pub act: BoardAct,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum BoardAct {
    Switch { is_on: bool },
    ShowBoard,
    ShowMain,
    Move { thread: u64, to: BoardPlace },
    Look { thread: u64 },
    Go { thread: u64, is_sure: bool },
    KeepBack,
    Start { thread: u64 },
    GroupBy { by: BoardBy },
    Fold { board: String, is_folded: bool },
    MoveBoard { board: String, step: BoardStep },
    NewTask { is_shown: bool },
    Fork { thread: u64 },
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum BoardStep {
    Up,
    Down,
    At { board: String },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum BoardBy {
    #[default]
    None,
    Project,
    Group,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BoardLane {
    pub board: String,
    pub name: String,
    pub is_folded: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BoardLanes {
    pub by: BoardBy,
    pub lanes: Vec<BoardLane>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum BoardPlace {
    Ready,
    NeedsYou,
    Parked,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Blocked {
    Starting,
    NoAgent,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Apparatus {
    pub is_on: bool,
    pub main: Option<u64>,
    pub blocked: Option<Blocked>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum BoardColumn {
    Ready,
    Working,
    NeedsYou,
    Parked,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum BoardLabel {
    Permission,
    Question,
    Message,
    Failed,
    Decide,
    Check,
    Reply,
    Stopped,
    Waiting,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BoardBelow {
    pub thread: u64,
    pub title: String,
    pub column: BoardColumn,
    pub label: Option<BoardLabel>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BoardWords {
    pub thread: u64,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BoardGoing {
    pub tip: Option<BoardWords>,
    pub ask: Option<BoardWords>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BoardCard {
    pub thread: u64,
    pub column: BoardColumn,
    pub label: Option<BoardLabel>,
    pub line: String,
    pub progress: String,
    pub risk: Option<String>,
    pub title: String,
    pub board: Option<String>,
    pub folder: String,
    pub parent: Option<String>,
    pub forked_from: Option<String>,
    pub no_fork: Option<String>,
    pub used: u64,
    pub below: Vec<BoardBelow>,
    pub can_settle: bool,
    pub asks_to_settle: bool,
    pub can_move: bool,
    pub can_be_ready: bool,
    pub can_start: bool,
    pub go: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Leading {
    pub column: Option<BoardColumn>,
    pub label: Option<BoardLabel>,
    pub line: String,
    pub written: String,
    pub needs_user: bool,
    pub is_back: bool,
    pub waiting: usize,
}
