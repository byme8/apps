use serde::Deserialize;

use super::StopReason;

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "how", rename_all = "camelCase")]
pub enum OwnTurn {
    Began,
    Ended { reason: StopReason },
    Failed { message: String },
}
