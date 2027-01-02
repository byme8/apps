use serde::{Deserialize, Serialize};

use super::acts::Id;

const MAX_NAME: usize = 64;
const UNNAMED: &str = "Unnamed device";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Versions {
    pub oldest: u32,
    pub newest: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outdated {
    Us,
    Them,
}

impl Versions {
    pub const OURS: Self = Self {
        oldest: 1,
        newest: 1,
    };

    pub fn agree(self, theirs: Self) -> Result<u32, Outdated> {
        if self.newest < theirs.oldest {
            Err(Outdated::Us)
        } else if theirs.newest < self.oldest {
            Err(Outdated::Them)
        } else {
            Ok(self.newest.min(theirs.newest))
        }
    }
}

impl Outdated {
    pub fn sentence(self, ours: &DeviceName, theirs: &DeviceName) -> String {
        let (old, new) = match self {
            Self::Us => (ours, theirs),
            Self::Them => (theirs, ours),
        };
        format!(
            "Update Harness on {}. It is too old for {}.",
            old.as_str(),
            new.as_str()
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeviceKind {
    Mac,
    Android,
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String")]
pub struct DeviceName(String);

fn is_shown(c: &char) -> bool {
    let is_hidden = matches!(
        *c,
        '\u{61c}'
            | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{feff}'
    );
    !c.is_control() && !is_hidden
}

impl From<String> for DeviceName {
    fn from(name: String) -> Self {
        let shown: String = name.chars().filter(is_shown).collect();
        let short: String = shown.trim().chars().take(MAX_NAME).collect();
        let name = short.trim_end();
        Self(if name.is_empty() { UNNAMED } else { name }.to_string())
    }
}

impl DeviceName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub versions: Versions,
    pub name: DeviceName,
    pub device: DeviceKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Welcome {
    pub versions: Versions,
    pub run: Id,
    pub name: DeviceName,
    pub device: DeviceKind,
}
