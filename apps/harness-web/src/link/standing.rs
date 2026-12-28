use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    #[default]
    Loading,
    Ready,
    Working,
    Stopped,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Given {
    pub number: u32,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Composed {
    pub number: u32,
    pub text: String,
    pub given: Vec<Given>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Piece {
    pub text: String,
    pub is_code: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Help {
    Remove,
    Settings,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Trouble {
    pub title: Vec<Piece>,
    pub detail: Vec<Piece>,
    pub stderr: String,
    pub helps: Vec<Help>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Offered {
    pub id: String,
    pub name: String,
    pub allows: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub label: String,
    pub description: String,
    pub preview: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub header: String,
    pub text: String,
    pub is_multiple: bool,
    pub options: Vec<Offer>,
    pub picked: Vec<u32>,
    pub is_other: bool,
    pub typed: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Ask {
    Permission {
        question: String,
        choices: Vec<Offered>,
    },
    Questions {
        questions: Vec<Question>,
        is_ready: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub id: u64,
    pub entry: Option<u64>,
    pub title: String,
    pub ask: Ask,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    pub agent: String,
    pub folder: String,
    pub phase: Phase,
    pub in_turn: bool,
    pub status: Option<String>,
    pub activity: Option<String>,
    pub preparing: Option<String>,
    pub trouble: Option<Trouble>,
    pub requests: Vec<Request>,
}
