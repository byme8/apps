mod acts;
mod facts;
mod held;
mod hello;
mod rows;

use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

pub use acts::{Act, ActResult, Id, MOST_TEXT};
pub use facts::{AgentName, Fact, FolderName, GroupName, List, Mark};
pub use hello::{DeviceKind, DeviceName, Hello, Outdated, Versions, Welcome};
pub use rows::{
    Asked, Asks, Counts, Entry, Outcome, Phase, Picture, Progress, Receipt, Row, RowChange,
    Standing, Step, ToolKind, Voice,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum FromClient {
    Hello(Hello),
    WatchList {},
    Open {
        thread: u64,
    },
    Leave {},
    Looking {
        is_looking: bool,
    },
    Older {
        thread: u64,
        before: u64,
    },
    Act {
        id: Id,
        act: Act,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum FromHost {
    Welcome(Welcome),
    NotLetIn {},
    List(List),
    Picture(Picture),
    Changed {
        thread: u64,
        changes: Vec<RowChange>,
    },
    Earlier {
        thread: u64,
        entries: Vec<Entry>,
        #[serde(default)]
        has_earlier: bool,
    },
    NotOpen {
        thread: u64,
        why: String,
    },
    Done {
        id: Id,
        result: ActResult,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

#[derive(Debug)]
pub struct Unreadable(serde_json::Error);

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a message could not be read, {:?} at {}",
            self.0.classify(),
            self.0.column()
        )
    }
}

impl std::error::Error for Unreadable {}

pub trait Message: Serialize + DeserializeOwned {}

impl Message for FromClient {}

impl Message for FromHost {}

pub fn write(message: &impl Message) -> Result<Vec<u8>, Unreadable> {
    serde_json::to_vec(message).map_err(Unreadable)
}

pub fn read<M: Message>(bytes: &[u8]) -> Result<M, Unreadable> {
    serde_json::from_slice(bytes).map_err(Unreadable)
}
