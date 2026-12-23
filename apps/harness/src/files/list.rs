use std::collections::VecDeque;
use std::ffi::OsStr;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use crate::process;

pub const FILES_MAX: usize = 50_000;
const SKIPPED: [&str; 3] = [".git", "node_modules", "target"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listing {
    pub files: Vec<String>,
    pub capped: bool,
}

pub fn list(folder: &Path) -> Listing {
    from_git(folder).unwrap_or_else(|| walk(folder))
}

fn from_git(folder: &Path) -> Option<Listing> {
    let mut command = process::program(Path::new("git"));
    command
        .current_dir(folder)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn().ok()?;
    let stdout = child.stdout.take()?;
    let mut reader = BufReader::new(stdout);
    let mut listing = Listing::default();
    let mut name = Vec::new();
    loop {
        name.clear();
        match reader.read_until(0, &mut name) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        if name.last() == Some(&0) {
            name.pop();
        }
        if listing.files.len() >= FILES_MAX {
            listing.capped = true;
            break;
        }
        if let Ok(path) = std::str::from_utf8(&name)
            && !path.is_empty()
        {
            listing.files.push(path.to_string());
        }
    }
    if listing.capped {
        let _ = child.kill();
        let _ = child.wait();
    } else if !child.wait().ok()?.success() {
        return None;
    }
    listing.files.sort();
    listing.files.dedup();
    Some(listing)
}

fn skipped(name: &OsStr) -> bool {
    SKIPPED.iter().any(|s| name == OsStr::new(s))
}

pub fn walk(folder: &Path) -> Listing {
    let mut listing = Listing::default();
    let mut pending: VecDeque<(PathBuf, String)> = VecDeque::new();
    pending.push_back((folder.to_path_buf(), String::new()));
    while let Some((dir, relative)) = pending.pop_front() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
        entries.sort_by_key(fs::DirEntry::file_name);
        for entry in entries {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let path = format!("{relative}{name}");
            if kind.is_dir() {
                if !skipped(OsStr::new(&name)) {
                    pending.push_back((entry.path(), format!("{path}/")));
                }
            } else if kind.is_file() {
                if listing.files.len() >= FILES_MAX {
                    listing.capped = true;
                    listing.files.sort();
                    return listing;
                }
                listing.files.push(path);
            }
        }
    }
    listing.files.sort();
    listing
}
