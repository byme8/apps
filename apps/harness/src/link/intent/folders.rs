use serde::Deserialize;
use ts_rs::TS;

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AtFolder {
    pub folder: String,
    pub act: FolderAct,
}

#[derive(Clone, Copy, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum FolderAct {
    Remove,
    Symbols { is_on: bool },
}
