use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub struct Loaded<T> {
    pub value: T,
    pub note: Option<String>,
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

pub fn set_aside_path(path: &Path) -> PathBuf {
    path.with_file_name(format!("{}.bad", file_name(path)))
}

pub fn read<T: Default>(
    path: &Path,
    parse: impl FnOnce(&str) -> Option<T>,
) -> io::Result<Loaded<T>> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Ok(Loaded {
                value: T::default(),
                note: None,
            });
        }
        Err(e) => return Err(e),
    };
    if let Some(value) = std::str::from_utf8(&bytes).ok().and_then(parse) {
        return Ok(Loaded { value, note: None });
    }
    let bad = set_aside_path(path);
    match fs::rename(path, &bad) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    Ok(Loaded {
        value: T::default(),
        note: Some(format!(
            "{} could not be read, so it was moved to {} and a new one was started.",
            file_name(path),
            file_name(&bad)
        )),
    })
}

pub fn write(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_file_name(format!("{}.{}.tmp", file_name(path), std::process::id()));
    let written = fs::write(&tmp, text).and_then(|()| fs::rename(&tmp, path));
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    written
}

#[cfg(test)]
#[path = "state_file_tests.rs"]
mod tests;
