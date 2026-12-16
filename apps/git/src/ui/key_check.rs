use gpui::{Keystroke, OperatingSystem};

use super::key_table::{KeyEntry, table};
use crate::keymap_file::KeymapFile;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyIssue {
    pub action: String,
    pub message: String,
}

impl KeyIssue {
    pub fn text(&self) -> String {
        format!("{}: {}", self.action, self.message)
    }
}

pub const HOST_OS: OperatingSystem = if cfg!(target_os = "macos") {
    OperatingSystem::Mac
} else if cfg!(target_os = "windows") {
    OperatingSystem::Windows
} else {
    OperatingSystem::Linux
};

pub fn parse_sequence(keys: &str) -> Result<Vec<Keystroke>, String> {
    let strokes: Vec<&str> = keys.split_whitespace().collect();
    if strokes.is_empty() {
        return Err(format!("\"{keys}\" has no keys"));
    }
    strokes
        .into_iter()
        .map(|s| match Keystroke::parse_with_os(s, HOST_OS) {
            Ok(k) if !k.key.is_empty() => Ok(k),
            _ => Err(format!(
                "\"{keys}\" is not a key gpui understands (\"{s}\")"
            )),
        })
        .collect()
}

pub fn normal(keys: &str) -> Option<String> {
    let strokes = parse_sequence(keys).ok()?;
    let parts: Vec<String> = strokes.iter().map(|k| k.unparse(HOST_OS)).collect();
    Some(parts.join(" "))
}

pub fn issues(file: &KeymapFile) -> Vec<KeyIssue> {
    let mut out = Vec::new();
    for (action, keys) in &file.bindings {
        if super::key_table::find(action).is_none() {
            out.push(KeyIssue {
                action: action.clone(),
                message: "unknown action".into(),
            });
            continue;
        }
        for key in keys {
            if let Err(message) = parse_sequence(key) {
                out.push(KeyIssue {
                    action: action.clone(),
                    message,
                });
            }
        }
    }
    out
}

fn valid(keys: &[String]) -> bool {
    keys.iter().all(|k| parse_sequence(k).is_ok())
}

pub fn effective(entry: &KeyEntry, file: &KeymapFile) -> Vec<String> {
    match file.bindings.get(entry.action) {
        Some(keys) if valid(keys) => keys.clone(),
        _ => entry.defaults.iter().map(|d| d.to_string()).collect(),
    }
}

pub fn overridden(entry: &KeyEntry, file: &KeymapFile) -> bool {
    let defaults: Vec<String> = entry.defaults.iter().map(|d| d.to_string()).collect();
    effective(entry, file) != defaults
}

pub fn all_effective(file: &KeymapFile) -> Vec<(&'static KeyEntry, Vec<String>)> {
    table().iter().map(|e| (e, effective(e, file))).collect()
}
