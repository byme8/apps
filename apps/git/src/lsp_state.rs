use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;
use std::sync::Mutex;

use serde_yaml_ng::Value;

use crate::state_file::{self, Loaded};

pub const FILE_NAME: &str = "lsp.yaml";

type Enabled = BTreeSet<String>;

static LOCK: Mutex<()> = Mutex::new(());
static TICKETS: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());

fn key(root: &Path) -> String {
    let text = root.to_string_lossy();
    let trimmed = text.trim_end_matches(['\\', '/']);
    if cfg!(windows) {
        trimmed.replace('/', "\\").to_lowercase()
    } else {
        trimmed.to_string()
    }
}

pub fn parse(text: &str) -> Option<Enabled> {
    match serde_yaml_ng::from_str::<Value>(text).ok()? {
        Value::Null => Some(Enabled::new()),
        Value::Sequence(items) => Some(
            items
                .into_iter()
                .filter_map(|i| i.as_str().map(str::to_string))
                .collect(),
        ),
        _ => None,
    }
}

pub fn load(dir: &Path, root: &Path) -> io::Result<Loaded<bool>> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Loaded { value, note } = state_file::read(&dir.join(FILE_NAME), parse)?;
    Ok(Loaded {
        value: value.contains(&key(root)),
        note,
    })
}

pub fn save_ticket(root: &Path) -> u64 {
    let mut tickets = TICKETS.lock().unwrap_or_else(|e| e.into_inner());
    let ticket = tickets.entry(key(root)).or_default();
    *ticket += 1;
    *ticket
}

fn is_latest(root: &Path, ticket: u64) -> bool {
    let tickets = TICKETS.lock().unwrap_or_else(|e| e.into_inner());
    tickets.get(&key(root)) == Some(&ticket)
}

pub fn save(dir: &Path, root: &Path, enabled: bool, ticket: u64) -> io::Result<Option<String>> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if !is_latest(root, ticket) {
        return Ok(None);
    }
    let path = dir.join(FILE_NAME);
    let Loaded {
        value: mut set,
        note,
    } = state_file::read(&path, parse)?;
    if enabled {
        set.insert(key(root));
    } else {
        set.remove(&key(root));
    }
    let text = serde_yaml_ng::to_string(&set).map_err(io::Error::other)?;
    state_file::write(&path, &text)?;
    Ok(note)
}
