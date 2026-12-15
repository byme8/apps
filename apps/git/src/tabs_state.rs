use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::sync::Mutex;

use serde_yaml_ng::{Mapping, Value};

use crate::state_file::{self, Loaded};

pub const FILE_NAME: &str = "tabs.yaml";

const GROUPS: [&str; 4] = ["staged", "changes", "untracked", "conflicts"];
const MODES: [&str; 4] = ["branches", "history", "changes", "files"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SavedKind {
    File { path: String },
    Diff { group: String, path: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedTab {
    pub kind: SavedKind,
    pub pinned: bool,
    pub preview: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SavedTabs {
    pub mode: Option<String>,
    pub tabs: Vec<SavedTab>,
    pub active: Option<usize>,
}

type Table = BTreeMap<String, SavedTabs>;

static LOCK: Mutex<()> = Mutex::new(());

pub fn key(root: &Path) -> String {
    let text = root.to_string_lossy();
    let trimmed = text.trim_end_matches(['\\', '/']);
    if cfg!(windows) {
        trimmed.replace('/', "\\").to_lowercase()
    } else {
        trimmed.to_string()
    }
}

fn text_of(map: &Mapping, name: &str) -> Option<String> {
    map.get(name)?.as_str().map(str::to_string)
}

fn flag_of(map: &Mapping, name: &str) -> bool {
    map.get(name).and_then(Value::as_bool).unwrap_or(false)
}

fn parse_tab(value: &Value) -> Option<SavedTab> {
    let map = value.as_mapping()?;
    let path = text_of(map, "path").filter(|p| !p.is_empty())?;
    let kind = match text_of(map, "kind")?.as_str() {
        "file" => SavedKind::File { path },
        "diff" => {
            let group = text_of(map, "group").filter(|g| GROUPS.contains(&g.as_str()))?;
            SavedKind::Diff { group, path }
        }
        _ => return None,
    };
    Some(SavedTab {
        kind,
        pinned: flag_of(map, "pinned"),
        preview: flag_of(map, "preview"),
    })
}

fn parse_entry(value: &Value) -> Option<SavedTabs> {
    let map = value.as_mapping()?;
    let mode = text_of(map, "mode").filter(|m| MODES.contains(&m.as_str()));
    let tabs: Vec<SavedTab> = map
        .get("tabs")
        .and_then(Value::as_sequence)
        .map(|items| items.iter().filter_map(parse_tab).collect())
        .unwrap_or_default();
    let active = map
        .get("active")
        .and_then(Value::as_u64)
        .and_then(|a| usize::try_from(a).ok())
        .filter(|a| *a < tabs.len());
    Some(SavedTabs { mode, tabs, active })
}

pub fn parse(text: &str) -> Option<BTreeMap<String, SavedTabs>> {
    let map = match serde_yaml_ng::from_str::<Value>(text).ok()? {
        Value::Null => return Some(Table::new()),
        Value::Mapping(map) => map,
        _ => return None,
    };
    let table = map
        .into_iter()
        .filter_map(|(k, v)| Some((k.as_str()?.to_string(), parse_entry(&v)?)))
        .collect();
    Some(table)
}

fn tab_value(tab: &SavedTab) -> Value {
    let mut map = Mapping::new();
    match &tab.kind {
        SavedKind::File { path } => {
            map.insert("kind".into(), "file".into());
            map.insert("path".into(), path.as_str().into());
        }
        SavedKind::Diff { group, path } => {
            map.insert("kind".into(), "diff".into());
            map.insert("group".into(), group.as_str().into());
            map.insert("path".into(), path.as_str().into());
        }
    }
    if tab.pinned {
        map.insert("pinned".into(), true.into());
    }
    if tab.preview {
        map.insert("preview".into(), true.into());
    }
    Value::Mapping(map)
}

fn entry_value(tabs: &SavedTabs) -> Value {
    let mut map = Mapping::new();
    if let Some(mode) = &tabs.mode {
        map.insert("mode".into(), mode.as_str().into());
    }
    if let Some(active) = tabs.active {
        map.insert("active".into(), Value::Number(active.into()));
    }
    map.insert(
        "tabs".into(),
        Value::Sequence(tabs.tabs.iter().map(tab_value).collect()),
    );
    Value::Mapping(map)
}

fn read(dir: &Path) -> io::Result<Loaded<Table>> {
    state_file::read(&dir.join(FILE_NAME), parse)
}

pub fn load(dir: &Path, root: &Path) -> io::Result<Loaded<SavedTabs>> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Loaded { mut value, note } = read(dir)?;
    Ok(Loaded {
        value: value.remove(&key(root)).unwrap_or_default(),
        note,
    })
}

pub fn save(dir: &Path, root: &Path, tabs: &SavedTabs) -> io::Result<Option<String>> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Loaded {
        value: mut table,
        note,
    } = read(dir)?;
    if *tabs == SavedTabs::default() {
        table.remove(&key(root));
    } else {
        table.insert(key(root), tabs.clone());
    }
    let mut out = Mapping::new();
    for (k, v) in &table {
        out.insert(k.as_str().into(), entry_value(v));
    }
    let text = serde_yaml_ng::to_string(&Value::Mapping(out)).map_err(io::Error::other)?;
    state_file::write(&dir.join(FILE_NAME), &text)?;
    Ok(note)
}

#[cfg(test)]
#[path = "tabs_state_tests.rs"]
mod tests;
