use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::link::threads::Mark;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Place {
    Under { thread: u64 },
    Group { group: u64 },
    Folder,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum GroupStep {
    Up,
    Down,
    At { group: u64 },
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum NotesStep {
    Typed { put: u32, text: String },
    Save { put: u32, text: String },
    UseTheirs,
    KeepMine,
    Leave,
    KeepEditing,
    Discard,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Placed {
    pub parent: Option<u64>,
    pub group: Option<u64>,
    pub below: usize,
    pub is_folded: bool,
    pub can_settle: bool,
    pub asks_to_settle: bool,
    pub is_settled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GroupItem {
    pub group: u64,
    pub name: String,
    pub count: usize,
    pub is_collapsed: bool,
    pub mark: Mark,
    pub has_notes: bool,
    pub is_first: bool,
    pub is_last: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GroupPlace {
    pub group: u64,
    pub name: String,
    pub takes: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Reach {
    pub thread: u64,
    pub under: Vec<u64>,
    pub groups: Vec<GroupPlace>,
    pub folder: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub settled: usize,
    pub is_settled: bool,
    pub search: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Parent {
    pub thread: u64,
    pub title: String,
    pub section: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Theirs {
    pub line: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NotesDialog {
    pub number: u32,
    pub group: u64,
    pub name: String,
    pub text: String,
    pub put: u32,
    pub theirs: Option<Theirs>,
    pub is_gone: bool,
    pub is_leaving: bool,
    pub can_save: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Writer {
    pub thread: u64,
    pub title: String,
    pub is_there: bool,
}
