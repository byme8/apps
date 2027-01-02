use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::{fs, io};

use harness_remote::seal::PublicKey;
use harness_remote::wire::{DeviceKind, DeviceName};
use serde::{Deserialize, Serialize};

use crate::state_file;

const FILE: &str = "sharing.json";
const VERSION: u32 = 1;
const NEWER: &str = "it was written by a newer version of Harness";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub key: PublicKey,
    pub name: DeviceName,
    pub kind: DeviceKind,
    pub sees_ours: bool,
    pub last_seen: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sharing {
    pub is_on: bool,
    pub port: Option<u16>,
    pub host_key: Option<PublicKey>,
    pub devices: Vec<Device>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredDevice {
    key: String,
    name: DeviceName,
    kind: DeviceKind,
    sees_ours: bool,
    last_seen: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    version: u32,
    is_on: bool,
    port: Option<u16>,
    host_key: Option<String>,
    devices: Vec<StoredDevice>,
}

#[derive(Deserialize)]
struct Written {
    version: u32,
}

pub struct SharingFile {
    path: PathBuf,
    now: Sharing,
    unreadable: Option<String>,
    unsaved: Option<String>,
}

fn key_of(text: &str) -> Result<PublicKey, String> {
    text.parse()
        .map_err(|_| "a key in it is damaged".to_string())
}

impl StoredDevice {
    fn read(self) -> Result<Device, String> {
        Ok(Device {
            key: key_of(&self.key)?,
            name: self.name,
            kind: self.kind,
            sees_ours: self.sees_ours,
            last_seen: self.last_seen,
        })
    }

    fn of(device: &Device) -> Self {
        Self {
            key: device.key.to_string(),
            name: device.name.clone(),
            kind: device.kind,
            sees_ours: device.sees_ours,
            last_seen: device.last_seen,
        }
    }
}

fn read(text: &str) -> Result<Sharing, String> {
    let damaged = |e: serde_json::Error| e.to_string();
    let Written { version } = serde_json::from_str(text).map_err(damaged)?;
    if version > VERSION {
        return Err(NEWER.to_string());
    }
    let stored: Stored = serde_json::from_str(text).map_err(damaged)?;
    let devices = stored.devices.into_iter().map(StoredDevice::read);
    Ok(Sharing {
        is_on: stored.is_on,
        port: stored.port,
        host_key: stored.host_key.as_deref().map(key_of).transpose()?,
        devices: devices.collect::<Result<_, _>>()?,
    })
}

fn text_of(sharing: &Sharing) -> io::Result<String> {
    let stored = Stored {
        version: VERSION,
        is_on: sharing.is_on,
        port: sharing.port,
        host_key: sharing.host_key.map(|key| key.to_string()),
        devices: sharing.devices.iter().map(StoredDevice::of).collect(),
    };
    Ok(serde_json::to_string_pretty(&stored)?)
}

impl SharingFile {
    pub fn open(folder: &Path) -> Self {
        let path = folder.join(FILE);
        let found = match fs::read_to_string(&path) {
            Ok(text) => read(&text),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Sharing::default()),
            Err(e) => Err(e.to_string()),
        };
        let (now, unreadable) = match found {
            Ok(now) => (now, None),
            Err(why) => (Sharing::default(), Some(why)),
        };
        Self {
            path,
            now,
            unreadable,
            unsaved: None,
        }
    }

    pub fn now(&self) -> &Sharing {
        &self.now
    }

    pub fn device(&self, key: &PublicKey) -> Option<&Device> {
        self.now.devices.iter().find(|device| device.key == *key)
    }

    pub fn unreadable(&self) -> Option<&str> {
        self.unreadable.as_deref()
    }

    pub fn unsaved(&self) -> Option<&str> {
        self.unsaved.as_deref()
    }

    pub fn change(&mut self, change: impl FnOnce(&mut Sharing)) {
        if self.unreadable.is_some() {
            return;
        }
        let before = self.now.clone();
        change(&mut self.now);
        if self.now != before || self.unsaved.is_some() {
            self.save();
        }
    }

    pub fn save_what_is_left(&mut self) {
        if self.unsaved.is_some() {
            self.save();
        }
    }

    fn save(&mut self) {
        let written = text_of(&self.now).and_then(|text| state_file::write(&self.path, &text));
        self.unsaved = written.err().map(|e| e.to_string());
    }
}
