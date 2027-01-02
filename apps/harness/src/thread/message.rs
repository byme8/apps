use serde::{Deserialize, Serialize};

use super::ThreadId;
use super::context::Context;

const NO_THREAD: ThreadId = ThreadId(0);
const WORKER: &str = "Worker: ";
const WORK: &str = "Background: ";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MessageId(pub u64);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<ImageFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<Sender>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<How>,
    #[serde(skip)]
    pub by_guest: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum How {
    Investigate,
    Do,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sender {
    pub thread: ThreadId,
    pub title: String,
}

impl Sender {
    pub fn of_run(name: &str) -> Self {
        Self {
            thread: NO_THREAD,
            title: format!("{WORKER}{name}"),
        }
    }

    pub fn of_work(name: &str) -> Self {
        Self {
            thread: NO_THREAD,
            title: format!("{WORK}{name}"),
        }
    }

    pub fn is_run(&self) -> bool {
        self.thread == NO_THREAD
    }

    pub fn is_work(&self) -> bool {
        self.is_run() && self.title.starts_with(WORK)
    }
}

impl Message {
    pub fn plain(text: &str) -> Self {
        Self {
            text: text.to_string(),
            ..Self::default()
        }
    }

    pub fn is_blank(&self) -> bool {
        self.text.trim().is_empty() && self.images.is_empty()
    }

    pub fn stays_out_of_box(&self) -> bool {
        self.from.is_some() || self.by_guest
    }

    pub fn is_same(&self, other: &Self) -> bool {
        let is_as_sent = self.from == other.from && self.how == other.how;
        self.text == other.text && self.images == other.images && is_as_sent
    }

    pub fn has_lines_in(&self, text: &str) -> bool {
        let starts_line = |before: &str| before.is_empty() || before.ends_with('\n');
        let ends_line = |after: &str| after.is_empty() || after.starts_with('\n');
        let mut found = text.match_indices(&self.text).map(|(at, _)| at);
        self.text.is_empty()
            || found.any(|at| {
                let (before, after) = (&text[..at], &text[at + self.text.len()..]);
                starts_line(before) && ends_line(after)
            })
    }
}

#[derive(Clone, Debug)]
pub struct Outgoing {
    pub id: MessageId,
    pub uuid: String,
    pub message: Message,
    pub context: Option<Context>,
}

pub(super) fn random_uuid() -> String {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).expect("random bytes of the system");
    let random = u128::from_be_bytes(bytes);
    let version = random & !(0xf << 76) | 0x4 << 76;
    let variant = version & !(0x3 << 62) | 0x2 << 62;
    let hex = format!("{variant:032x}");
    let parts = [
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ];
    parts.join("-")
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ImageFile(pub String);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SendMode {
    #[default]
    Queue,
    Steer,
}
