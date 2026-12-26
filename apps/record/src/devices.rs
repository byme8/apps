use std::path::PathBuf;

use cpal::traits::{DeviceTrait, HostTrait};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mic {
    pub id: String,
    pub name: String,
    #[serde(default = "enabled")]
    pub enabled: bool,
}

fn enabled() -> bool {
    true
}

pub fn inputs() -> Vec<Mic> {
    if crate::fixture::requested() {
        return crate::fixture::mics();
    }
    let host = cpal::default_host();
    let Ok(devices) = host.input_devices() else {
        return Vec::new();
    };
    devices
        .filter_map(|d| {
            let id = d.id().ok()?.to_string();
            let name = d
                .description()
                .map(|x| x.name().to_string())
                .unwrap_or_else(|_| id.clone());
            Some(Mic {
                id,
                name,
                enabled: true,
            })
        })
        .collect()
}

pub fn open(id: &str) -> Option<cpal::Device> {
    cpal::default_host().device_by_id(&id.parse().ok()?)
}

#[derive(Default, Serialize, Deserialize)]
pub struct Settings {
    pub priority: Vec<Mic>,
    #[serde(default)]
    pub flows: Vec<PathBuf>,
}

pub fn app_dir() -> Option<PathBuf> {
    ui_kit_gpui::app_dirs::app("record")
}

fn settings_path() -> Option<PathBuf> {
    if crate::fixture::requested() {
        return None;
    }
    Some(app_dir()?.join("settings.json"))
}

impl Settings {
    pub fn load() -> Self {
        settings_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = settings_path().ok_or("No settings folder")?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn remember_flow(&mut self, path: PathBuf) {
        if !self.flows.contains(&path) {
            self.flows.push(path);
            let _ = self.save();
        }
    }

    pub fn learn(&mut self, present: &[Mic]) -> bool {
        let mut changed = false;
        for mic in present {
            match self.priority.iter_mut().find(|m| m.id == mic.id) {
                Some(known) if known.name != mic.name => {
                    known.name = mic.name.clone();
                    changed = true;
                }
                Some(_) => {}
                None => {
                    self.priority.push(mic.clone());
                    changed = true;
                }
            }
        }
        changed
    }

    pub fn ranked_ids(&self) -> Vec<String> {
        self.priority
            .iter()
            .filter(|m| m.enabled)
            .map(|m| m.id.clone())
            .collect()
    }
}

pub fn first_present(ranked: &[String], present: &[Mic]) -> Option<String> {
    ranked
        .iter()
        .find(|id| present.iter().any(|m| &m.id == *id))
        .cloned()
}
