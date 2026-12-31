use std::collections::VecDeque;
use std::ffi::OsStr;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::SystemTime;

use crate::process;

pub const FILES_MAX: usize = 50_000;
pub const SOURCE_MAX: u64 = 1024 * 1024;
const SKIPPED: [&str; 3] = [".git", "node_modules", "target"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listing {
    pub files: Vec<String>,
    pub capped: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub path: String,
    pub size: u64,
    pub changed: SystemTime,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sources {
    pub files: Vec<Source>,
    pub capped: bool,
}

pub fn list(folder: &Path) -> Listing {
    from_git(folder, &|_| true).unwrap_or_else(|_| walk(folder))
}

pub fn sources(
    folder: &Path,
    in_git: bool,
    keep: &dyn Fn(&str) -> bool,
) -> Result<Sources, String> {
    let listing = if in_git {
        from_git(folder, keep)?
    } else {
        walk_kept(folder, keep)
    };
    let files = listing
        .files
        .into_iter()
        .filter_map(|path| {
            let about = fs::symlink_metadata(folder.join(&path)).ok()?;
            let fits = about.is_file() && about.len() <= SOURCE_MAX;
            fits.then_some(())?;
            Some(Source {
                path,
                size: about.len(),
                changed: about.modified().ok()?,
            })
        })
        .collect();
    Ok(Sources {
        files,
        capped: listing.capped,
    })
}

fn from_git(folder: &Path, keep: &dyn Fn(&str) -> bool) -> Result<Listing, String> {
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
    let mut child = command
        .spawn()
        .map_err(|error| format!("git could not be started: {error}"))?;
    let stdout = child.stdout.take().ok_or("git gave no output")?;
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
        let path = std::str::from_utf8(&name).unwrap_or_default();
        if !keep(path) {
            continue;
        }
        if listing.files.len() >= FILES_MAX {
            listing.capped = true;
            break;
        }
        if !path.is_empty() {
            listing.files.push(path.to_string());
        }
    }
    if listing.capped {
        let _ = child.kill();
        let _ = child.wait();
    } else {
        let status = child.wait().map_err(|error| error.to_string())?;
        if !status.success() {
            return Err(format!("git ls-files failed: {status}"));
        }
    }
    listing.files.sort();
    listing.files.dedup();
    Ok(listing)
}

pub fn left_out(root: &Path, in_git: bool, path: &str) -> Result<Option<String>, String> {
    let folders = path.rsplit_once('/').map_or("", |(folders, _)| folders);
    let mut folders = folders.split('/').filter(|name| !name.is_empty());
    if !in_git {
        let name = folders.find(|name| skipped(OsStr::new(name)));
        return Ok(name.map(|name| format!("it is in a folder named {name}")));
    }
    let mut at = root.to_path_buf();
    for name in folders {
        at.push(name);
        let git = at.join(".git");
        if git.is_file() || git.join("HEAD").is_file() {
            return Ok(Some(format!("{name} is a git repository of its own")));
        }
    }
    let output = process::program(Path::new("git"))
        .current_dir(root)
        .args(["check-ignore", "-q", "--", &format!("./{path}")])
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("git could not be started: {error}"))?;
    Ok(match output.status.code() {
        Some(0) => Some("git ignores it".into()),
        Some(1) => None,
        _ => Some(format!(
            "git says “{}”",
            String::from_utf8_lossy(&output.stderr).trim()
        )),
    })
}

fn skipped(name: &OsStr) -> bool {
    SKIPPED.iter().any(|s| name == OsStr::new(s))
}

pub fn walk(folder: &Path) -> Listing {
    walk_kept(folder, &|_| true)
}

fn walk_kept(folder: &Path, keep: &dyn Fn(&str) -> bool) -> Listing {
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
            } else if kind.is_file() && keep(&path) {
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
