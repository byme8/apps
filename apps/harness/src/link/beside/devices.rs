use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum DevicesAct {
    Share { is_on: bool },
    OtherPort,
    Pair,
    StopPairing,
    CopyLink,
    Unpair { key: String },
    SeesOurs { key: String, is_on: bool },
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DeviceAnswer {
    pub question: u64,
    pub lets_in: bool,
    pub sees_ours: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DeviceQuestion {
    pub number: u64,
    pub name: String,
    pub digits: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PairingCode {
    pub path: String,
    pub size: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PairedDevice {
    pub key: String,
    pub name: String,
    pub sees_ours: bool,
    pub is_connected: bool,
    pub last_seen: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Devices {
    pub is_on: bool,
    pub can_share: bool,
    pub can_pair: bool,
    pub waits: Option<String>,
    pub trouble: Option<String>,
    pub has_port_taken: bool,
    pub code: Option<PairingCode>,
    pub devices: Vec<PairedDevice>,
}
