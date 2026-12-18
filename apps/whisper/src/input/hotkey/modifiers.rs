use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Modifier {
    Function,
    LeftControl,
    RightControl,
    LeftOption,
    RightOption,
    LeftShift,
    RightShift,
    LeftCommand,
    RightCommand,
}

impl Modifier {
    pub const ALL: [Modifier; 9] = [
        Modifier::Function,
        Modifier::LeftControl,
        Modifier::RightControl,
        Modifier::LeftOption,
        Modifier::RightOption,
        Modifier::LeftShift,
        Modifier::RightShift,
        Modifier::LeftCommand,
        Modifier::RightCommand,
    ];

    fn bit(self) -> u16 {
        1 << (self as u16)
    }

    #[cfg(target_os = "windows")]
    pub fn label(self) -> &'static str {
        match self {
            Modifier::Function => "Fn",
            Modifier::LeftControl => "Left Ctrl",
            Modifier::RightControl => "Right Ctrl",
            Modifier::LeftOption => "Left Alt",
            Modifier::RightOption => "Right Alt",
            Modifier::LeftShift => "Left Shift",
            Modifier::RightShift => "Right Shift",
            Modifier::LeftCommand => "Left Win",
            Modifier::RightCommand => "Right Win",
        }
    }

    #[cfg(not(target_os = "windows"))]
    pub fn label(self) -> &'static str {
        match self {
            Modifier::Function => "fn",
            Modifier::LeftControl => "Left ⌃",
            Modifier::RightControl => "Right ⌃",
            Modifier::LeftOption => "Left ⌥",
            Modifier::RightOption => "Right ⌥",
            Modifier::LeftShift => "Left ⇧",
            Modifier::RightShift => "Right ⇧",
            Modifier::LeftCommand => "Left ⌘",
            Modifier::RightCommand => "Right ⌘",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(into = "Vec<Modifier>", from = "Vec<Modifier>")]
pub struct Modifiers(u16);

impl Modifiers {
    pub const NONE: Modifiers = Modifiers(0);

    pub fn of(list: &[Modifier]) -> Self {
        list.iter().fold(Self::NONE, |set, m| set.with(*m))
    }

    pub fn with(self, modifier: Modifier) -> Self {
        Modifiers(self.0 | modifier.bit())
    }

    pub fn without(self, modifier: Modifier) -> Self {
        Modifiers(self.0 & !modifier.bit())
    }

    pub fn contains(self, modifier: Modifier) -> bool {
        self.0 & modifier.bit() != 0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn is_superset_of(self, other: Modifiers) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn is_strict_superset_of(self, other: Modifiers) -> bool {
        self != other && self.is_superset_of(other)
    }

    pub fn iter(self) -> impl Iterator<Item = Modifier> {
        Modifier::ALL.into_iter().filter(move |m| self.contains(*m))
    }
}

impl From<Vec<Modifier>> for Modifiers {
    fn from(list: Vec<Modifier>) -> Self {
        Modifiers::of(&list)
    }
}

impl From<Modifiers> for Vec<Modifier> {
    fn from(set: Modifiers) -> Self {
        set.iter().collect()
    }
}
