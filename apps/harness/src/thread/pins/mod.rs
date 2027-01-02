use super::Thread;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    User,
    Agent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    Page { entry: u64 },
    Note { text: String, entry: Option<u64> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin {
    pub name: String,
    pub by: By,
    pub updated: u64,
    pub what: What,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pinning {
    New,
    Replaced,
    HasNote,
}

#[derive(Default)]
pub struct Pins {
    list: Vec<Pin>,
    is_changed: bool,
}

pub fn same_name(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    words.join(" ").to_lowercase()
}

impl Pin {
    fn is_named(&self, same: &str) -> bool {
        same_name(&self.name) == same
    }
}

impl Pins {
    pub fn kept(list: Vec<Pin>) -> Self {
        Self {
            list,
            is_changed: false,
        }
    }

    pub fn named(&self, name: &str) -> Option<&Pin> {
        let same = same_name(name);
        self.list.iter().find(|pin| pin.is_named(&same))
    }

    pub fn by_name(&self) -> Vec<&Pin> {
        let mut pins: Vec<_> = self.list.iter().collect();
        pins.sort_by_cached_key(|pin| same_name(&pin.name));
        pins
    }

    pub fn pin_page(&mut self, name: &str, entry: u64, by: By, at: u64) -> Pinning {
        let mut pin = Pin {
            name: name.to_string(),
            by,
            updated: at,
            what: What::Page { entry },
        };
        let same = same_name(name);
        let old = self.list.iter_mut().find(|pin| pin.is_named(&same));
        let pinning = match old {
            Some(Pin {
                what: What::Note { .. },
                ..
            }) => return Pinning::HasNote,
            Some(old) => {
                if old.by == By::User {
                    pin.by = By::User;
                }
                *old = pin;
                Pinning::Replaced
            }
            None => {
                self.list.push(pin);
                Pinning::New
            }
        };
        self.is_changed = true;
        pinning
    }

    pub fn unpin(&mut self, name: &str) {
        let same = same_name(name);
        let before = self.list.len();
        self.list.retain(|pin| !pin.is_named(&same));
        self.is_changed |= self.list.len() != before;
    }

    pub fn has_unsaved(&self) -> bool {
        self.is_changed
    }

    pub fn collect(&mut self) -> Option<Vec<Pin>> {
        std::mem::take(&mut self.is_changed).then(|| self.list.clone())
    }
}

impl Thread {
    pub fn pins(&self) -> &Pins {
        &self.pins
    }

    pub fn pins_mut(&mut self) -> &mut Pins {
        &mut self.pins
    }
}
