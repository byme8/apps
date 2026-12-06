use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::sync::Mutex;

use crate::state_file::{self, Loaded};

pub const FILE_NAME: &str = "wrap.yaml";
pub const PROSE: &[&str] = &[
    "md", "markdown", "mdx", "txt", "text", "rst", "adoc", "asciidoc", "org",
];

pub type Table = BTreeMap<String, bool>;

static LOCK: Mutex<()> = Mutex::new(());

pub fn kind(path: &str) -> String {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let kind = match name.rsplit_once('.') {
        Some((_, ext)) if !ext.is_empty() => ext,
        _ => name,
    };
    kind.to_lowercase()
}

pub fn describe(path: &str) -> String {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    match name.rsplit_once('.') {
        Some((_, ext)) if !ext.is_empty() => format!(".{} files", ext.to_lowercase()),
        _ => format!("files named {name}"),
    }
}

pub fn wraps(table: &Table, path: &str) -> bool {
    let kind = kind(path);
    table
        .get(&kind)
        .copied()
        .unwrap_or_else(|| PROSE.contains(&kind.as_str()))
}

pub fn parse(text: &str) -> Option<Table> {
    serde_yaml_ng::from_str::<Option<Table>>(text)
        .ok()
        .map(Option::unwrap_or_default)
}

pub fn load(dir: &Path) -> io::Result<Loaded<Table>> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    state_file::read(&dir.join(FILE_NAME), parse)
}

pub fn save(dir: &Path, table: &Table) -> io::Result<()> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let text = serde_yaml_ng::to_string(table).map_err(io::Error::other)?;
    state_file::write(&dir.join(FILE_NAME), &text)
}
