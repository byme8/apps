use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum View {
    Waiting {
        text: String,
    },
    Document {
        address: String,
        note: Option<String>,
    },
    Site {
        url: String,
        address: String,
    },
    Refused {
        text: String,
        url: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Large {
    pub number: u32,
    pub thread: u64,
    pub title: String,
    pub path: Option<String>,
    pub view: View,
}
