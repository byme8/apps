use std::fmt::Write;

use serde::{Deserialize, Serialize};

const ID_BYTES: usize = 16;

pub const MOST_TEXT: usize = 128 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct Id(String);

impl Id {
    pub fn random() -> Self {
        let mut bytes = [0u8; ID_BYTES];
        getrandom::fill(&mut bytes).expect("the system gives random bytes");
        let mut text = String::with_capacity(ID_BYTES * 2);
        for byte in bytes {
            let _ = write!(text, "{byte:02x}");
        }
        Self(text)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Id {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let is_hex = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
        if text.len() == ID_BYTES * 2 && text.bytes().all(is_hex) {
            Ok(Self(text))
        } else {
            Err("not an id")
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Act {
    Send {
        thread: u64,
        text: String,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ActResult {
    Sent {},
    Steered {},
    Queued {
        #[serde(default)]
        is_held: bool,
    },
    Refused {
        why: String,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}
