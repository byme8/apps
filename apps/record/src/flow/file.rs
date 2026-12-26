use std::fs;
use std::io;
use std::path::Path;
use std::time::SystemTime;

use super::Filter;
pub use super::file_parse::{name_in, parse};
use super::file_text::text;

const LARGEST: u64 = 1_000_000;

pub enum Problem {
    Missing,
    Invalid(String),
}

#[derive(Clone, Copy, PartialEq)]
pub struct Stamp {
    modified: Option<SystemTime>,
    length: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Content {
    pub name: String,
    pub filters: Vec<Filter>,
}

fn unreadable(error: io::Error) -> Problem {
    match error.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => Problem::Missing,
        _ => Problem::Invalid(format!("it cannot be read: {error}")),
    }
}

pub fn stamp(path: &Path) -> Result<Stamp, Problem> {
    let about = fs::metadata(path).map_err(unreadable)?;
    if !about.is_file() {
        return Err(Problem::Invalid("it is not a file".into()));
    }
    if about.len() > LARGEST {
        return Err(Problem::Invalid("it is larger than 1 MB".into()));
    }
    Ok(Stamp {
        modified: about.modified().ok(),
        length: about.len(),
    })
}

pub fn read(path: &Path) -> Result<String, Problem> {
    stamp(path)?;
    let bytes = fs::read(path).map_err(unreadable)?;
    String::from_utf8(bytes).map_err(|_| Problem::Invalid("it is not UTF-8 text".into()))
}

pub fn stem(path: &Path) -> String {
    let stem = path.file_stem().unwrap_or(path.as_os_str());
    stem.to_string_lossy().into_owned()
}

pub fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

pub fn write(path: &Path, name: &str, filters: &[Filter]) -> Result<String, String> {
    let text = text(name, filters);
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut temp = target.clone().into_os_string();
    temp.push(format!(".{}.tmp", std::process::id()));
    let written = fs::write(&temp, &text).and_then(|()| fs::rename(&temp, &target));
    if let Err(error) = written {
        let _ = fs::remove_file(&temp);
        return Err(format!("{} was not written: {error}", path.display()));
    }
    Ok(text)
}
