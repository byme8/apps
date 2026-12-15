use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Deserializer, Serialize};
use serde_yaml_ng::Value;

use crate::lsp::ServerKind;
use crate::state_file::{self, Loaded};

pub const FILE_NAME: &str = "lsp.yaml";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoLsp {
    #[serde(default)]
    pub enabled: bool,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "single_paths"
    )]
    pub scopes: BTreeMap<String, String>,
}

fn single_paths<'de, D: Deserializer<'de>>(
    source: D,
) -> Result<BTreeMap<String, String>, D::Error> {
    let raw = BTreeMap::<String, Value>::deserialize(source)?;
    Ok(raw
        .into_iter()
        .filter_map(|(kind, value)| Some((kind, value.as_str()?.to_owned())))
        .collect())
}

impl RepoLsp {
    pub fn scope(&self, kind: ServerKind) -> Option<&String> {
        self.scopes.get(kind.key())
    }
}

pub enum Change {
    Enabled(bool),
    Scope(ServerKind, Option<String>),
}

impl Change {
    fn field(&self) -> &'static str {
        match self {
            Change::Enabled(_) => "enabled",
            Change::Scope(kind, _) => kind.key(),
        }
    }
}

type All = BTreeMap<String, RepoLsp>;

static LOCK: Mutex<()> = Mutex::new(());
static TICKETS: Mutex<BTreeMap<(String, &'static str), u64>> = Mutex::new(BTreeMap::new());

fn key(root: &Path) -> String {
    let text = root.to_string_lossy();
    let trimmed = text.trim_end_matches(['\\', '/']);
    if cfg!(windows) {
        trimmed.replace('/', "\\").to_lowercase()
    } else {
        trimmed.to_string()
    }
}

pub fn parse(text: &str) -> Option<All> {
    match serde_yaml_ng::from_str::<Value>(text).ok()? {
        Value::Null => Some(All::new()),
        Value::Sequence(items) => Some(
            items
                .into_iter()
                .filter_map(|i| i.as_str().map(str::to_string))
                .map(|repo| {
                    let on = RepoLsp {
                        enabled: true,
                        ..RepoLsp::default()
                    };
                    (repo, on)
                })
                .collect(),
        ),
        value @ Value::Mapping(_) => serde_yaml_ng::from_value(value).ok(),
        _ => None,
    }
}

pub fn load(dir: &Path, root: &Path) -> io::Result<Loaded<RepoLsp>> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Loaded { value, note } = state_file::read(&dir.join(FILE_NAME), parse)?;
    Ok(Loaded {
        value: value.get(&key(root)).cloned().unwrap_or_default(),
        note,
    })
}

pub fn save_ticket(root: &Path, change: &Change) -> u64 {
    let mut tickets = TICKETS.lock().unwrap_or_else(|e| e.into_inner());
    let ticket = tickets.entry((key(root), change.field())).or_default();
    *ticket += 1;
    *ticket
}

fn is_latest(root: &Path, change: &Change, ticket: u64) -> bool {
    let tickets = TICKETS.lock().unwrap_or_else(|e| e.into_inner());
    tickets.get(&(key(root), change.field())) == Some(&ticket)
}

pub fn save(dir: &Path, root: &Path, change: Change, ticket: u64) -> io::Result<Option<String>> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if !is_latest(root, &change, ticket) {
        return Ok(None);
    }
    let path = dir.join(FILE_NAME);
    let Loaded {
        value: mut all,
        note,
    } = state_file::read(&path, parse)?;
    let repo = all.entry(key(root)).or_default();
    match change {
        Change::Enabled(on) => repo.enabled = on,
        Change::Scope(kind, Some(chosen)) => {
            repo.scopes.insert(kind.key().to_owned(), chosen);
        }
        Change::Scope(kind, None) => {
            repo.scopes.remove(kind.key());
        }
    }
    if *repo == RepoLsp::default() {
        all.remove(&key(root));
    }
    let text = serde_yaml_ng::to_string(&all).map_err(io::Error::other)?;
    state_file::write(&path, &text)?;
    Ok(note)
}
