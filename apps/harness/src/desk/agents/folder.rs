use std::path::{Path, PathBuf, is_separator};

use super::{MOST_SHOWN, and_more};
use crate::store::record::{Record, Saved};

#[cfg(unix)]
fn identity(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;

    let found = std::fs::metadata(path).ok()?;
    Some((found.dev(), found.ino()))
}

#[cfg(not(unix))]
fn identity(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path).ok()
}

fn absolute(given: &str, own: &Path) -> PathBuf {
    let of_home = given
        .strip_prefix('~')
        .filter(|rest| rest.is_empty() || rest.starts_with(is_separator));
    match of_home.zip(std::env::home_dir()) {
        Some((rest, home)) => home.join(rest.trim_start_matches(is_separator)),
        None => own.join(given),
    }
}

pub fn starts(saved: &Saved, own: &Record) -> Vec<PathBuf> {
    let folders = saved.start_folders(&own.folder).into_iter();
    let folders = folders.skip(usize::from(own.is_main));
    folders.map(PathBuf::from).collect()
}

pub fn lines(folders: &[PathBuf]) -> Vec<String> {
    let shown = folders.iter().take(MOST_SHOWN);
    shown
        .map(|folder| folder.display().to_string())
        .chain(and_more(folders.len()))
        .collect()
}

fn named<'a>(given: &str, known: &'a [PathBuf]) -> Option<&'a PathBuf> {
    let is_named = |folder: &&PathBuf| folder.file_name().is_some_and(|name| name == given.trim());
    let mut named = known.iter().filter(is_named);
    named.next().filter(|_| named.next().is_none())
}

pub fn find(given: &str, known: &[PathBuf], own: &Path) -> Result<PathBuf, String> {
    let wanted = absolute(given, own);
    let is_same = |folder: &&PathBuf| {
        identity(&wanted).is_some_and(|wanted| identity(folder) == Some(wanted))
    };
    let found = known
        .iter()
        .find(|folder| **folder == wanted)
        .or_else(|| known.iter().find(is_same))
        .or_else(|| named(given, known));
    found.cloned().ok_or_else(|| {
        format!(
            "{} is not a folder of Harness, so no thread was started. The user can add it in the sidebar. Threads can start in:\n{}",
            wanted.display(),
            lines(known).join("\n")
        )
    })
}
