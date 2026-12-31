use serde::Serialize;
use ts_rs::TS;

use super::around::together::{GroupItem, NotesDialog, Parent, Placed};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Mark {
    None,
    Finished,
    Working,
    Held,
    Failed,
    Asking,
    Waiting,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ThreadItem {
    pub id: u64,
    pub title: String,
    pub folder: Option<String>,
    pub agent: String,
    pub used: u64,
    pub is_draft: bool,
    pub mark: Mark,
    pub unavailable: Option<String>,
    pub has_session: bool,
    pub has_unsent: bool,
    pub asks_before_removal: bool,
    pub level: usize,
    pub placed: Placed,
    pub group_name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RunItem {
    pub thread: u64,
    pub id: String,
    pub name: String,
    pub about: Option<String>,
    pub mark: Mark,
    pub level: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ListItem {
    Section {
        name: String,
        tooltip: Option<String>,
        folder: Option<String>,
        count: usize,
        is_collapsed: bool,
        mark: Mark,
    },
    Thread(Box<ThreadItem>),
    Run(RunItem),
    Group(GroupItem),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ListEntry {
    pub key: String,
    pub item: ListItem,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ThreadTitle {
    pub thread: u64,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Head {
    pub thread: u64,
    pub title: String,
    pub folder: String,
    pub path: String,
    pub is_draft: bool,
    pub has_session: bool,
    pub asks_before_removal: bool,
    pub unknown_agent: Option<String>,
    pub placed: Placed,
    pub place: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub path: String,
    pub name: String,
    pub is_chosen: bool,
    pub is_removable: bool,
    pub symbols_from: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub text: String,
    pub is_failure: bool,
    pub can_hide: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Listed {
    pub title: String,
    pub folder: String,
    pub state: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Dialog {
    Confirm {
        number: u32,
        title: String,
        about: Option<String>,
        sentences: Vec<String>,
        listed: Vec<Listed>,
        confirm: String,
        only_this: Option<String>,
        is_destructive: bool,
    },
    Name {
        number: u32,
        title: String,
        text: String,
        confirm: String,
        problem: Option<String>,
    },
    Parents {
        number: u32,
        offered: Vec<Parent>,
    },
    Notes(Box<NotesDialog>),
}
