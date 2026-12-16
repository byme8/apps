use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

pub const FILE_NAME: &str = "keymap.yaml";
const HEADER: &str = "# Git key bindings. An action left out keeps its default keys.
# Keys use gpui syntax: cmd-, ctrl-, alt-, shift-; a space separates the strokes of a sequence. [] removes every key.
# Save the file and Git rebinds within a second. `agit check-keys` checks it.
";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeymapFile {
    pub bindings: BTreeMap<String, Vec<String>>,
}

pub struct Known<'a> {
    pub action: &'a str,
    pub title: &'a str,
    pub group: &'a str,
    pub defaults: &'a [&'a str],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    #[serde(default)]
    bindings: Option<BTreeMap<String, Vec<String>>>,
}

pub fn path() -> Option<PathBuf> {
    crate::recent::state_dir().map(|dir| dir.join(FILE_NAME))
}

pub fn parse(text: &str) -> Result<KeymapFile, String> {
    if text.trim().is_empty() {
        return Ok(KeymapFile::default());
    }
    let raw: Option<Raw> = serde_yaml_ng::from_str(text).map_err(|e| e.to_string())?;
    Ok(KeymapFile {
        bindings: raw.and_then(|r| r.bindings).unwrap_or_default(),
    })
}

pub fn load(path: &Path) -> Result<KeymapFile, String> {
    match fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(KeymapFile::default()),
        Err(err) => Err(err.to_string()),
    }
}

fn quoted(keys: &[String]) -> String {
    let items: Vec<String> = keys.iter().map(|k| format!("{k:?}")).collect();
    format!("[{}]", items.join(", "))
}

pub fn render(file: &KeymapFile, known: &[Known]) -> String {
    let mut out = String::from(HEADER);
    out.push_str("bindings:\n");
    let mut group = "";
    for k in known {
        if k.group != group {
            group = k.group;
            out.push_str(&format!("  # {group}\n"));
        }
        let defaults: Vec<String> = k.defaults.iter().map(|d| d.to_string()).collect();
        let (lead, keys) = match file.bindings.get(k.action) {
            Some(keys) => ("", keys),
            None => ("# ", &defaults),
        };
        out.push_str(&format!(
            "  {lead}{}: {}  # {}\n",
            k.action,
            quoted(keys),
            k.title
        ));
    }
    let unknown = file
        .bindings
        .iter()
        .filter(|(name, _)| !known.iter().any(|k| k.action == name.as_str()));
    for (name, keys) in unknown {
        out.push_str(&format!("  {name}: {}\n", quoted(keys)));
    }
    out
}

pub fn default_text(known: &[Known]) -> String {
    render(&KeymapFile::default(), known)
}

pub fn save(path: &Path, file: &KeymapFile, known: &[Known]) -> io::Result<()> {
    ui_kit_gpui::appearance_store::write_atomic(path, &render(file, known))
}

pub fn ensure_default(path: &Path, known: &[Known]) -> io::Result<()> {
    if path.exists() {
        return Ok(());
    }
    save(path, &KeymapFile::default(), known)
}
