use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LineSide {
    Old,
    New,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Cited {
    Reply {
        text: String,
    },
    Lines {
        path: String,
        side: LineSide,
        first: u32,
        last: u32,
        text: String,
    },
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Citing {
    pub thread: u64,
    pub entry: u64,
    pub what: Cited,
    pub comment: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Citation {
    pub id: u64,
    pub source: String,
    pub is_code: bool,
    pub quote: String,
    pub comment: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Got {
    Whole,
    Text,
    Mention,
    Counted,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Topic {
    pub title: String,
    pub entries: String,
    pub is_one: bool,
    pub got: Got,
    pub text: String,
}
