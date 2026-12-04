use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::recent_json::{parse, to_json};
use crate::state_file::{self, Loaded};

pub const DIR_VAR: &str = "NOBS_GIT_STATE_DIR";
pub const FILE_NAME: &str = "recent.json";
pub const CAP: usize = 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recent {
    pub path: PathBuf,
    pub opened: u64,
    pub active: Option<PathBuf>,
}

impl Recent {
    pub fn name(&self) -> String {
        self.path.file_name().map_or_else(
            || self.path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        )
    }

    pub fn shown(&self) -> String {
        let text = self.path.display().to_string();
        if cfg!(windows) {
            text.replace('/', "\\")
        } else {
            text
        }
    }

    pub fn exists(&self) -> bool {
        self.path.is_dir()
    }
}

pub fn state_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(DIR_VAR).filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    if cfg!(test) {
        return None;
    }
    let suite = ui_kit_gpui::appearance_store::default_path()?;
    Some(suite.parent()?.join("Git"))
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub fn same(a: &Path, b: &Path) -> bool {
    let (sa, sb) = (a.to_string_lossy(), b.to_string_lossy());
    let trim = |s: &str| s.trim_end_matches(['\\', '/']).to_string();
    let textual = if cfg!(windows) {
        trim(&sa.replace('/', "\\")).to_lowercase() == trim(&sb.replace('/', "\\")).to_lowercase()
    } else {
        trim(&sa) == trim(&sb)
    };
    textual
        || matches!(
            (std::fs::canonicalize(a), std::fs::canonicalize(b)),
            (Ok(ca), Ok(cb)) if ca == cb
        )
}

static LOCK: Mutex<()> = Mutex::new(());

fn read(dir: &Path) -> io::Result<Loaded<Vec<Recent>>> {
    let mut loaded = state_file::read(&dir.join(FILE_NAME), parse)?;
    loaded.value.sort_by_key(|r| std::cmp::Reverse(r.opened));
    loaded.value.truncate(CAP);
    Ok(loaded)
}

pub fn load(dir: &Path) -> io::Result<Loaded<Vec<Recent>>> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    read(dir)
}

fn update(dir: &Path, change: impl FnOnce(&mut Vec<Recent>)) -> io::Result<Loaded<Vec<Recent>>> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut loaded = read(dir)?;
    change(&mut loaded.value);
    state_file::write(&dir.join(FILE_NAME), &to_json(&loaded.value))?;
    Ok(loaded)
}

#[cfg(test)]
pub fn record(dir: &Path, path: &Path, opened: u64) -> io::Result<Loaded<Vec<Recent>>> {
    record_active(dir, path, opened, None)
}

pub fn record_active(
    dir: &Path,
    path: &Path,
    opened: u64,
    active: Option<&Path>,
) -> io::Result<Loaded<Vec<Recent>>> {
    update(dir, |list| {
        list.retain(|r| !same(&r.path, path));
        list.insert(
            0,
            Recent {
                path: path.to_path_buf(),
                opened,
                active: active.map(Path::to_path_buf),
            },
        );
        list.truncate(CAP);
    })
}

pub fn remove(dir: &Path, path: &Path) -> io::Result<Loaded<Vec<Recent>>> {
    update(dir, |list| list.retain(|r| !same(&r.path, path)))
}
