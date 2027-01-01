use serde::Deserialize;

use super::{Harness, Mode};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    Plan,
    Asks,
    Edits,
    Reviewed,
    Free,
}

impl Level {
    pub const UNKNOWN: Self = Self::Asks;

    fn is_met_by(self, other: Self) -> bool {
        match self {
            Self::Plan => other == Self::Plan,
            _ => other != Self::Plan && other <= self,
        }
    }
}

pub fn as_strict<'a>(offered: impl Iterator<Item = &'a Mode>, level: Level) -> Option<&'a Mode> {
    offered
        .filter(|mode| level.is_met_by(mode.level))
        .max_by_key(|mode| mode.level)
}

impl Harness {
    pub fn level_of(&self, mode: &str) -> Level {
        self.mode(mode).map_or(Level::UNKNOWN, |mode| mode.level)
    }
}
