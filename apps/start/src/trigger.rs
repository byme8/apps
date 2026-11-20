use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trigger {
    #[default]
    AltSpace,
    CtrlSpace,
    WinKey,
}

impl Trigger {
    pub const ALL: [Trigger; 3] = [Trigger::AltSpace, Trigger::CtrlSpace, Trigger::WinKey];

    pub fn label(self) -> &'static str {
        match self {
            Trigger::AltSpace => "Alt+Space",
            Trigger::CtrlSpace => "Ctrl+Space",
            Trigger::WinKey => "Windows key",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }

    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "trigger_tests.rs"]
mod tests;
