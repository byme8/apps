use serde::Serialize;
use ts_rs::TS;

use super::change::Counts;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Sides {
    pub old: Option<String>,
    pub new: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Part {
    Text {
        text: String,
        language: Option<String>,
        is_cut: bool,
    },
    Diff {
        path: String,
        counts: Option<Counts>,
        patch: Option<String>,
        sides: Option<Sides>,
        is_too_large: bool,
    },
    Hidden {
        what: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Body {
    pub command: Option<String>,
    pub paths: Vec<String>,
    pub fields: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub script: Option<String>,
    pub parts: Vec<Part>,
}
