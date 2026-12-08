use std::collections::BTreeMap;
#[cfg(not(target_os = "windows"))]
use std::path::Path;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::item::{Item, Target};
use crate::matching::Run;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Command {
    pub name: String,
    pub target: Target,
}

const HISTORY_CAP: usize = 500;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct HistoryEntry {
    query: String,
    key: String,
    count: u64,
    last: u64,
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct Store {
    #[serde(default)]
    pub commands: Vec<Command>,
    #[serde(default)]
    launches: BTreeMap<String, u64>,
    #[serde(default)]
    last_used: BTreeMap<String, u64>,
    #[serde(default)]
    history: Vec<HistoryEntry>,
    #[serde(default)]
    pub show_app_icons: bool,
    #[serde(default)]
    pub trigger: crate::trigger::Trigger,
    #[serde(skip)]
    path: Option<PathBuf>,
    #[serde(skip)]
    load_error: Option<String>,
}

pub fn default_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|h| Path::new(&h).join("Library").join("Application Support"))?;
    #[cfg(all(unix, not(target_os = "macos")))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".config")))?;
    Some(base.join("NoBS").join("Start").join("commands.json"))
}

fn launch_key(item: &Item) -> String {
    format!("{:?}:{}", item.target.kind(), item.name)
}

impl Store {
    pub fn load() -> Self {
        match default_path() {
            Some(path) => Self::load_from(path),
            None => Self::default(),
        }
    }

    pub fn load_from(path: PathBuf) -> Self {
        let unreadable = |e: &dyn std::fmt::Display| Store {
            load_error: Some(format!(
                "{} could not be read ({e}); changes are not saved.",
                path.display()
            )),
            ..Store::default()
        };
        let mut store = match std::fs::read_to_string(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Store::default(),
            Err(e) => unreadable(&e),
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|e| unreadable(&e)),
        };
        store.path = Some(path);
        store
    }

    pub fn load_error(&self) -> Option<&str> {
        self.load_error.as_deref()
    }

    pub fn save(&self) -> Result<(), String> {
        if let Some(e) = &self.load_error {
            return Err(e.clone());
        }
        let Some(path) = &self.path else {
            return Err("No settings folder (APPDATA is not set).".into());
        };
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn items(&self) -> Vec<Item> {
        self.commands
            .iter()
            .map(|c| Item {
                name: c.name.clone(),
                target: c.target.clone(),
            })
            .collect()
    }

    pub fn launches(&self, item: &Item) -> u64 {
        self.launches.get(&launch_key(item)).copied().unwrap_or(0)
    }

    pub fn last_used(&self, item: &Item) -> u64 {
        self.last_used.get(&launch_key(item)).copied().unwrap_or(0)
    }

    pub fn runs(&self, item: &Item) -> Vec<Run<'_>> {
        let key = launch_key(item);
        self.history
            .iter()
            .filter(|h| h.key == key)
            .map(|h| Run {
                query: &h.query,
                count: h.count,
                last: h.last,
            })
            .collect()
    }

    pub fn bump(&mut self, item: &Item, query: &str) {
        self.record(item, query, now());
    }

    fn record(&mut self, item: &Item, query: &str, at: u64) {
        let key = launch_key(item);
        *self.launches.entry(key.clone()).or_insert(0) += 1;
        self.last_used.insert(key.clone(), at);
        let query = query.trim().to_lowercase();
        if query.is_empty() {
            return;
        }
        match self
            .history
            .iter_mut()
            .find(|h| h.key == key && h.query == query)
        {
            Some(h) => {
                h.count += 1;
                h.last = at;
            }
            None => self.history.push(HistoryEntry {
                query,
                key,
                count: 1,
                last: at,
            }),
        }
        if self.history.len() > HISTORY_CAP {
            self.history.sort_by_key(|h| std::cmp::Reverse(h.last));
            self.history.truncate(HISTORY_CAP);
        }
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        self.commands
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(name))
    }

    pub fn position(&self, key: &Command) -> Option<usize> {
        self.commands
            .iter()
            .position(|c| c.name == key.name && c.target == key.target)
    }

    pub fn put(&mut self, replacing: Option<&Command>, command: Command) {
        match replacing.and_then(|k| self.position(k)) {
            Some(i) => self.commands[i] = command,
            None => self.commands.push(command),
        }
    }

    pub fn remove(&mut self, key: &Command) -> Option<Command> {
        self.position(key).map(|i| self.commands.remove(i))
    }
}

#[cfg(test)]
#[path = "commands_tests.rs"]
mod tests;
