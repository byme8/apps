use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TerminalAct {
    Open,
    Hide,
    Type { text: String, is_binary: bool },
    Size { cols: u16, rows: u16 },
    Taken { view: u32, bytes: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TerminalPanel {
    pub thread: u64,
    pub run: u32,
}
