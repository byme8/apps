use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AtBoard {
    pub act: BoardAct,
}

#[derive(Clone, Copy, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum BoardAct {
    Switch { is_on: bool },
    ShowBoard,
    ShowMain,
    Done { thread: u64 },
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
    Waiting,
    Working,
    NeedsYou,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum BoardLabel {
    Permission,
    Question,
    Message,
    Result,
    Reply,
    Stopped,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BoardCard {
    pub thread: u64,
    pub column: BoardColumn,
    pub label: Option<BoardLabel>,
    pub line: String,
    pub title: String,
    pub folder: String,
    pub parent: Option<String>,
    pub can_settle: bool,
    pub asks_to_settle: bool,
    pub has_done: bool,
    pub can_drop: bool,
}
