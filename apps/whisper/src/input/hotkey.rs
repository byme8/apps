use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::language::Language;

mod assignments;
mod key_names;
mod modifiers;
use key_names::platform_name;
pub use modifiers::{Modifier, Modifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Key(pub u16);

impl Key {
    #[cfg(target_os = "macos")]
    pub const ESCAPE: Key = Key(53);
    #[cfg(not(target_os = "macos"))]
    pub const ESCAPE: Key = Key(0x1B);

    #[cfg(target_os = "macos")]
    pub const M: Key = Key(46);
    #[cfg(not(target_os = "macos"))]
    pub const M: Key = Key(0x4D);

    pub fn label(self) -> String {
        match platform_name(self.0) {
            Some(name) => name.to_owned(),
            None => format!("Key {}", self.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Hotkey {
    pub modifiers: Modifiers,
    pub key: Option<Key>,
}

impl Hotkey {
    pub fn modifier(modifier: Modifier) -> Self {
        Hotkey {
            modifiers: Modifiers::NONE.with(modifier),
            key: None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.modifiers.is_empty() && self.key.is_none()
    }

    pub fn is_pure_modifier(&self) -> bool {
        self.key.is_none() && !self.modifiers.is_empty()
    }

    pub fn is_prefix_of(&self, other: &Hotkey) -> bool {
        self != other && self.key.is_none() && other.modifiers.is_superset_of(self.modifiers)
    }

    pub fn overlaps(&self, other: &Hotkey) -> bool {
        self.is_prefix_of(other) || other.is_prefix_of(self)
    }

    pub fn label(&self) -> String {
        let mut parts: Vec<String> = self
            .modifiers
            .iter()
            .map(|m| m.label().to_owned())
            .collect();
        parts.extend(self.key.map(Key::label));
        if parts.is_empty() {
            "—".to_owned()
        } else {
            parts.join(" + ")
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HotkeyOwner {
    Profile(Language),
    MonitoringToggle,
}

impl HotkeyOwner {
    pub const ALL: [HotkeyOwner; 3] = [
        HotkeyOwner::Profile(Language::Ukrainian),
        HotkeyOwner::Profile(Language::English),
        HotkeyOwner::MonitoringToggle,
    ];
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HotkeyRejection {
    Empty {
        owner: HotkeyOwner,
    },
    Overlap {
        owner: HotkeyOwner,
        proposed: Hotkey,
        conflicting_owner: HotkeyOwner,
        conflicting: Hotkey,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HotkeyAssignments {
    pub ukrainian: Hotkey,
    pub english: Hotkey,
    pub monitoring_toggle: Hotkey,
}

impl Default for HotkeyAssignments {
    #[cfg(target_os = "windows")]
    fn default() -> Self {
        HotkeyAssignments {
            ukrainian: Hotkey::modifier(Modifier::RightOption),
            english: Hotkey::modifier(Modifier::RightControl),
            monitoring_toggle: Hotkey {
                modifiers: Modifiers::of(&[
                    Modifier::LeftControl,
                    Modifier::LeftOption,
                    Modifier::LeftShift,
                ]),
                key: Some(Key::M),
            },
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn default() -> Self {
        HotkeyAssignments {
            ukrainian: Hotkey::modifier(Modifier::RightOption),
            english: Hotkey::modifier(Modifier::RightCommand),
            monitoring_toggle: Hotkey {
                modifiers: Modifiers::of(&[
                    Modifier::LeftControl,
                    Modifier::LeftOption,
                    Modifier::LeftCommand,
                ]),
                key: Some(Key::M),
            },
        }
    }
}

impl HotkeyAssignments {
    pub fn get(&self, owner: HotkeyOwner) -> Hotkey {
        match owner {
            HotkeyOwner::Profile(Language::Ukrainian) => self.ukrainian,
            HotkeyOwner::Profile(Language::English) => self.english,
            HotkeyOwner::MonitoringToggle => self.monitoring_toggle,
        }
    }

    pub fn owner_of(&self, hotkey: &Hotkey) -> Option<HotkeyOwner> {
        HotkeyOwner::ALL
            .into_iter()
            .find(|owner| self.get(*owner) == *hotkey)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyEvent {
    ModifiersChanged {
        modifiers: Modifiers,
        at: Instant,
    },
    KeyDown {
        key: Key,
        modifiers: Modifiers,
        at: Instant,
    },
    KeyUp {
        key: Key,
        modifiers: Modifiers,
        at: Instant,
    },
    PointerDown {
        at: Instant,
    },
}
