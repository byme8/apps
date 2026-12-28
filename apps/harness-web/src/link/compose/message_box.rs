use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::options::Worth;
use crate::link::intent::Typed;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SendMode {
    Queue,
    Steer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Goes {
    #[default]
    Now,
    Queue,
    Steer,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum BoxAct {
    Upload {
        number: u32,
    },
    GiveUpUpload {
        number: u32,
    },
    RemoveImage {
        name: String,
    },
    PasteFiles,
    TakeDrop {
        drag: u32,
    },
    Inserted {
        number: u32,
        typed: Typed,
    },
    PickSendMode {
        mode: SendMode,
    },
    Edit {
        key: u64,
    },
    TypeEdit {
        key: u64,
        text: String,
    },
    KeepEdit {
        key: u64,
        text: String,
    },
    RestoreEdit {
        key: u64,
    },
    SteerNow {
        key: u64,
    },
    RemoveWaiting {
        key: u64,
    },
    SendNext,
    SearchFiles {
        number: u32,
        typed: String,
    },
    SetOption {
        option: String,
        worth: Worth,
    },
    PickAgent {
        agent: String,
        model: Option<String>,
    },
    MoveDraft {
        folder: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KeptImage {
    pub name: String,
    pub address: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Insert {
    pub number: u32,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WaitingMessage {
    pub key: u64,
    pub text: String,
    pub about: Option<String>,
    pub can_edit: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Editing {
    pub key: u64,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Waiting {
    pub messages: Vec<WaitingMessage>,
    pub is_held: bool,
    pub why: Option<String>,
    pub refusal: Option<String>,
    pub editing: Option<Editing>,
    pub has_steering: bool,
    pub can_steer: bool,
    pub can_send_next: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MessageBox {
    pub images: Vec<KeptImage>,
    pub is_adding: bool,
    pub settled: u32,
    pub problem: Option<String>,
    pub refusal: Option<String>,
    pub inserts: Vec<Insert>,
    pub can_send: bool,
    pub is_busy: bool,
    pub goes: Goes,
    pub send_mode: Option<SendMode>,
    pub queue: Waiting,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentCommand {
    pub name: String,
    pub description: String,
    pub hint: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum FilesState {
    Reading,
    Ready,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FoundFiles {
    pub number: u32,
    pub state: FilesState,
    pub paths: Vec<String>,
    pub is_capped: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Drag {
    pub number: u32,
    pub x: i32,
    pub y: i32,
    pub is_dropped: bool,
}
