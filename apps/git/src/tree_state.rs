use std::collections::{BTreeMap, HashSet};
use std::io;
use std::path::Path;
use std::sync::Mutex;

use serde_yaml_ng::Value;

use crate::state_file::{self, Loaded};

pub const FILE_NAME: &str = "tree.yaml";

type Table = BTreeMap<String, Vec<String>>;

static LOCK: Mutex<()> = Mutex::new(());

fn key(root: &Path) -> String {
    let text = root.to_string_lossy();
    let trimmed = text.trim_end_matches(['\\', '/']);
    if cfg!(windows) {
        trimmed.replace('/', "\\").to_lowercase()
    } else {
        trimmed.to_string()
    }
}

pub fn parse(text: &str) -> Option<Table> {
    let map = match serde_yaml_ng::from_str::<Value>(text).ok()? {
        Value::Null => return Some(Table::new()),
        Value::Mapping(map) => map,
        _ => return None,
    };
    let table = map
        .into_iter()
        .filter_map(|(k, v)| {
            let Value::Sequence(items) = v else {
                return None;
            };
            let keys = items
                .into_iter()
                .filter_map(|i| i.as_str().map(str::to_string))
                .collect();
            Some((k.as_str()?.to_string(), keys))
        })
        .collect();
    Some(table)
}

fn read(dir: &Path) -> io::Result<Loaded<Table>> {
    state_file::read(&dir.join(FILE_NAME), parse)
}

pub fn load(dir: &Path, root: &Path) -> io::Result<Loaded<HashSet<String>>> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Loaded { mut value, note } = read(dir)?;
    let set = value.remove(&key(root)).unwrap_or_default();
    Ok(Loaded {
        value: set.into_iter().collect(),
        note,
    })
}

pub fn save(dir: &Path, root: &Path, collapsed: &HashSet<String>) -> io::Result<Option<String>> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Loaded {
        value: mut table,
        note,
    } = read(dir)?;
    let mut keys: Vec<String> = collapsed.iter().cloned().collect();
    keys.sort();
    if keys.is_empty() {
        table.remove(&key(root));
    } else {
        table.insert(key(root), keys);
    }
    let text = serde_yaml_ng::to_string(&table).map_err(io::Error::other)?;
    state_file::write(&dir.join(FILE_NAME), &text)?;
    Ok(note)
}
