use serde::{Deserialize, Serialize};

use crate::audio::InputDevice;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceEntry {
    pub id: String,
    pub name: String,
    pub blocked: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevicePolicy {
    pub entries: Vec<DeviceEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoInputReason {
    NothingConnected,
    EverythingConnectedIsBlocked { blocked: Vec<String> },
}

impl NoInputReason {
    pub fn message(&self) -> String {
        match self {
            NoInputReason::NothingConnected => "No audio input is connected.".to_owned(),
            NoInputReason::EverythingConnectedIsBlocked { blocked } => {
                let verb = if blocked.len() == 1 { "is" } else { "are" };
                let noun = if blocked.len() == 1 {
                    "input"
                } else {
                    "inputs"
                };
                format!("The only connected {noun} {verb} blocked by your device policy.")
            }
        }
    }
}

const SYNTHETIC_DEFAULT_PREFIX: &str = "CADefaultDeviceAggregate";

impl DevicePolicy {
    fn position(&self, id: &str) -> Option<usize> {
        self.entries.iter().position(|e| e.id == id)
    }

    pub fn is_blocked(&self, id: &str) -> bool {
        self.entries.iter().any(|e| e.id == id && e.blocked)
    }

    pub fn record_seen(&mut self, present: &[InputDevice]) -> Vec<String> {
        let mut added = Vec::new();
        for device in present {
            if device.id.starts_with(SYNTHETIC_DEFAULT_PREFIX) {
                continue;
            }
            match self.position(&device.id) {
                Some(index) => self.entries[index].name = device.name.clone(),
                None => {
                    self.entries.push(DeviceEntry {
                        id: device.id.clone(),
                        name: device.name.clone(),
                        blocked: false,
                    });
                    added.push(device.id.clone());
                }
            }
        }
        added
    }

    pub fn move_to(&mut self, id: &str, index: usize) {
        let Some(source) = self.position(id) else {
            return;
        };
        let entry = self.entries.remove(source);
        self.entries.insert(index.min(self.entries.len()), entry);
    }

    pub fn set_blocked(&mut self, id: &str, name: &str, blocked: bool) {
        match self.position(id) {
            Some(index) => {
                self.entries[index].blocked = blocked;
                self.entries[index].name = name.to_owned();
            }
            None => self.entries.push(DeviceEntry {
                id: id.to_owned(),
                name: name.to_owned(),
                blocked,
            }),
        }
    }

    pub fn resolve(&self, present: &[InputDevice]) -> Result<InputDevice, NoInputReason> {
        if present.is_empty() {
            return Err(NoInputReason::NothingConnected);
        }
        let ranked = self
            .entries
            .iter()
            .filter(|e| !e.blocked)
            .filter_map(|e| present.iter().find(|d| d.id == e.id));
        let unknown = present.iter().filter(|d| self.position(&d.id).is_none());
        ranked.chain(unknown).next().cloned().ok_or_else(|| {
            NoInputReason::EverythingConnectedIsBlocked {
                blocked: present.iter().map(|d| d.id.clone()).collect(),
            }
        })
    }
}
