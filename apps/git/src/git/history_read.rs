use std::collections::HashMap;
use std::fs::Metadata;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use super::cmd::{self, GitError, GitResult};
use super::content::MAX_BYTES;
use super::history::{Content, DROPPED, Data, LARGE, Stamp, UNREADABLE};
use super::history_budget::BUDGET_BYTES;

const MAX_HASHED: u64 = 100 * 1024 * 1024;
const MAX_FAILURES: usize = 50;
const CLOCK_GRAIN: Duration = Duration::from_secs(2);

pub struct Wanted {
    pub path: String,
    pub stamp: Stamp,
    pub disk_blob: Option<String>,
}

pub fn look(root: &Path, path: &str) -> Stamp {
    match std::fs::symlink_metadata(root.join(path)) {
        Ok(m) if m.file_type().is_symlink() => Stamp::Link,
        Ok(m) if m.is_file() => m
            .modified()
            .map_or(Stamp::Unknown, |at| Stamp::File(m.len(), at)),
        Ok(_) => Stamp::Nothing,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Stamp::Nothing,
        Err(e) if e.kind() == std::io::ErrorKind::NotADirectory => Stamp::Nothing,
        Err(_) => Stamp::Unknown,
    }
}

#[cfg(unix)]
fn touched(m: &Metadata) -> Option<SystemTime> {
    use std::os::unix::fs::MetadataExt;
    Some(SystemTime::UNIX_EPOCH + Duration::from_secs(m.ctime().max(0) as u64))
}

#[cfg(not(unix))]
fn touched(m: &Metadata) -> Option<SystemTime> {
    m.created().ok().max(m.modified().ok())
}

pub fn touched_since(root: &Path, path: &str, since: Option<SystemTime>) -> bool {
    let at = std::fs::symlink_metadata(root.join(path))
        .ok()
        .and_then(|m| touched(&m));
    match (at, since) {
        (Some(at), Some(since)) => at + CLOCK_GRAIN >= since,
        _ => true,
    }
}

#[cfg(unix)]
fn mode(root: &Path, path: &str) -> Option<u32> {
    use std::os::unix::fs::PermissionsExt;
    let meta = std::fs::metadata(root.join(path)).ok()?;
    Some(meta.permissions().mode() & 0o777)
}

#[cfg(not(unix))]
fn mode(_: &Path, _: &str) -> Option<u32> {
    None
}

fn len(stamp: Stamp) -> u64 {
    match stamp {
        Stamp::File(len, _) => len,
        _ => 0,
    }
}

fn batchable(path: &str) -> bool {
    !path.contains(['\n', '\r']) && !path.starts_with('"')
}

fn hash_paths(root: &Path, paths: &[&str], filtered: bool) -> GitResult<Vec<Option<String>>> {
    let mut ids: Vec<Option<String>> = Vec::with_capacity(paths.len());
    let mut failures = 0;
    while ids.len() < paths.len() {
        let mut c = cmd::command(root);
        c.args(["hash-object", "--stdin-paths"]);
        if !filtered {
            c.arg("--no-filters");
        }
        let input = paths[ids.len()..].join("\n") + "\n";
        let out = cmd::output_piped(c, input.as_bytes())?;
        ids.extend(
            cmd::lossy(&out.stdout)
                .lines()
                .map(|l| Some(l.trim().into())),
        );
        if ids.len() < paths.len() {
            failures += 1;
            if failures > MAX_FAILURES {
                return Err(GitError::new(cmd::lossy(&out.stderr).trim()));
            }
            ids.push(None);
        }
    }
    ids.truncate(paths.len());
    Ok(ids)
}

fn hash_bytes(root: &Path, path: &str, bytes: &[u8]) -> GitResult<Vec<String>> {
    let id = |args: &[&str]| {
        cmd::output_with_stdin(root, args, bytes).map(|out| cmd::lossy(&out).trim().to_string())
    };
    let raw = id(&["hash-object", "--stdin"])?;
    let filtered = id(&["hash-object", "--stdin", "--path", path]);
    Ok(ids_of(filtered.ok(), Some(raw)))
}

fn ids_of(filtered: Option<String>, raw: Option<String>) -> Vec<String> {
    let mut ids: Vec<String> = filtered.into_iter().chain(raw).collect();
    ids.dedup();
    ids
}

enum Bytes {
    Held(Arc<[u8]>),
    Large,
    Failed,
}

pub fn read_all(root: &Path, wanted: Vec<Wanted>) -> GitResult<HashMap<String, (Content, Stamp)>> {
    let mut total = 0;
    let mut files: Vec<(Wanted, Bytes)> = Vec::with_capacity(wanted.len());
    let mut done = HashMap::new();
    for w in wanted {
        let bytes = if len(w.stamp) > MAX_BYTES {
            Bytes::Large
        } else {
            match std::fs::read(root.join(&w.path)) {
                Ok(b) => Bytes::Held(b.into()),
                Err(_) => Bytes::Failed,
            }
        };
        match bytes {
            Bytes::Failed => {
                let content = Content::missing(UNREADABLE, Vec::new());
                done.insert(w.path, (content, Stamp::Unknown));
            }
            Bytes::Held(b) if total + b.len() > BUDGET_BYTES => {
                let ids = hash_bytes(root, &w.path, &b)?;
                done.insert(w.path, (Content::missing(DROPPED, ids), w.stamp));
            }
            bytes => {
                if let Bytes::Held(b) = &bytes {
                    total += b.len();
                }
                files.push((w, bytes));
            }
        }
    }
    let hashed: Vec<usize> = (0..files.len())
        .filter(|&i| len(files[i].0.stamp) <= MAX_HASHED && batchable(&files[i].0.path))
        .collect();
    let names: Vec<&str> = hashed.iter().map(|&i| files[i].0.path.as_str()).collect();
    let mut ids: HashMap<usize, Vec<String>> = HashMap::new();
    let filtered = hash_paths(root, &names, true)?;
    let raw = hash_paths(root, &names, false)?;
    for ((i, filtered), raw) in hashed.iter().zip(filtered).zip(raw) {
        if filtered.is_some() && raw.is_some() {
            ids.insert(*i, ids_of(filtered, raw));
        }
    }
    for (i, (w, bytes)) in files.into_iter().enumerate() {
        let steady = look(root, &w.path).same(w.stamp);
        let known = ids.remove(&i).filter(|_| steady);
        let content = match bytes {
            Bytes::Held(b) => Content {
                ids: match known {
                    Some(ids) => ids,
                    None => hash_bytes(root, &w.path, &b)?,
                },
                data: Data::Held(b),
                mode: mode(root, &w.path),
            },
            _ => Content::missing(
                LARGE,
                known.unwrap_or_else(|| w.disk_blob.into_iter().collect()),
            ),
        };
        done.insert(w.path, (content, w.stamp));
    }
    Ok(done)
}
