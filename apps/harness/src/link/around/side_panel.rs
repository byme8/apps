use std::sync::Arc;

use serde::{Deserialize, Serialize, Serializer};
use ts_rs::TS;

use crate::link::scope::Scope;

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SidePanelAct {
    ShowFile { path: String },
    ShowContext { scope: Scope, entry: u64 },
    ShowPage { name: String },
    ShowNote { name: String },
    PinPage { entry: u64 },
    PinNote { entry: u64, name: String },
    Unpin { name: String, entry: Option<u64> },
    Back,
    Forward,
    Close,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SideShown {
    Context {
        scope: Scope,
        entry: u64,
        line: String,
    },
    File {
        path: String,
        parts: Vec<String>,
    },
    Page {
        name: String,
        entry: Option<u64>,
        path: Option<String>,
    },
    Note {
        name: String,
        entry: Option<u64>,
        is_pinned: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SideView {
    Waiting {
        text: String,
    },
    Text {
        notes: Vec<String>,
    },
    Document {
        address: String,
        note: Option<String>,
    },
    Refused {
        text: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SidePanel {
    pub thread: u64,
    pub step: u32,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub shown: SideShown,
    pub view: SideView,
}

#[derive(Clone, Debug)]
pub struct SideText {
    pub revision: u32,
    pub text: Arc<String>,
}

impl PartialEq for SideText {
    fn eq(&self, other: &Self) -> bool {
        self.revision == other.revision
    }
}

pub fn whole<S: Serializer>(text: &Option<Arc<String>>, to: S) -> Result<S::Ok, S::Error> {
    text.as_deref().serialize(to)
}
