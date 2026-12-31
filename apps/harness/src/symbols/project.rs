use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::Stdio;

use crate::process;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub root: PathBuf,
    pub folder: PathBuf,
    pub in_git: bool,
}

impl Project {
    pub fn of(folder: &Path) -> Result<Self, String> {
        let folder = canonical(folder)
            .map_err(|error| format!("The folder {} cannot be used: {error}", folder.display()))?;
        let top = top_of(&folder)?;
        Ok(Self {
            in_git: top.is_some(),
            root: top.unwrap_or_else(|| folder.clone()),
            folder,
        })
    }

    pub fn locate_known(&self, path: &Path) -> io::Result<PathBuf> {
        canonical(&self.folder.join(path))
    }

    pub fn locate(&self, path: &str) -> Result<PathBuf, String> {
        canonical(&self.folder.join(path)).map_err(|error| {
            let reason = if error.kind() == io::ErrorKind::NotFound {
                "does not exist".to_string()
            } else {
                format!("cannot be opened: {error}")
            };
            format!(
                "{path} {reason}. Paths are relative to {}.",
                self.folder.display()
            )
        })
    }

    pub fn within_root(&self, full: &Path) -> Result<String, String> {
        let inside = full.strip_prefix(&self.root).map_err(|_| {
            format!(
                "{} is outside the project {}.",
                full.display(),
                self.root.display()
            )
        })?;
        Ok(slashed(inside))
    }

    pub fn shown(&self, inside: &str) -> String {
        let full = self.root.join(inside);
        let mut from = self.folder.components().peekable();
        let mut to = full.components().peekable();
        while from.peek().is_some() && from.peek() == to.peek() {
            from.next();
            to.next();
        }
        let mut path: PathBuf = from.map(|_| Component::ParentDir).collect();
        path.extend(to);
        slashed(&path)
    }

    pub fn is_same_file(&self, one: &str, other: &str) -> bool {
        let full = |inside: &str| canonical(&self.root.join(inside)).ok();
        full(one).is_some_and(|one| full(other) == Some(one))
    }
}

fn slashed(path: &Path) -> String {
    path.components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn canonical(path: &Path) -> io::Result<PathBuf> {
    let full = fs::canonicalize(path)?;
    if cfg!(windows)
        && let Some(plain) = full.to_str().and_then(|full| full.strip_prefix(r"\\?\"))
        && plain.as_bytes().get(1) == Some(&b':')
    {
        return Ok(PathBuf::from(plain));
    }
    Ok(full)
}

fn top_of(folder: &Path) -> Result<Option<PathBuf>, String> {
    let output = process::program(Path::new("git"))
        .current_dir(folder)
        .env("LC_ALL", "C")
        .args(["rev-parse", "--show-toplevel"])
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("git could not be started: {error}"))?;
    if output.status.success() {
        let top = String::from_utf8_lossy(&output.stdout);
        let top = top.trim_end_matches(['\n', '\r']);
        return canonical(Path::new(top))
            .map(Some)
            .map_err(|error| format!("The repository {top} cannot be used: {error}"));
    }
    let reason = String::from_utf8_lossy(&output.stderr);
    if reason.contains("not a git repository") {
        return Ok(None);
    }
    Err(format!("git failed: {}", reason.trim()))
}
