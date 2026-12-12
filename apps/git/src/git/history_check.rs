use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

use super::cmd::{self, GitResult};
use super::history::{Content, Data, Known, Stamp};
use super::history_read::{self, Wanted, look};
use super::history_restore::Plan;

pub struct Ready {
    pub before: Content,
    pub stamp: Stamp,
    pub other_case: bool,
}

#[derive(Default)]
pub struct Names(HashMap<PathBuf, HashSet<OsString>>);

impl Names {
    pub fn exact(&mut self, root: &Path, path: &str) -> bool {
        let mut dir = root.to_path_buf();
        for name in path.split('/') {
            let names = self.0.entry(dir.clone()).or_insert_with(|| {
                let entries = std::fs::read_dir(&dir).into_iter().flatten().flatten();
                entries.map(|e| e.file_name()).collect()
            });
            if !names.contains(std::ffi::OsStr::new(name)) {
                return false;
            }
            dir.push(name);
        }
        true
    }
}

fn git_name(name: &str) -> bool {
    let plain = name.trim_end_matches(['.', ' ']);
    plain.eq_ignore_ascii_case(".git") || plain.eq_ignore_ascii_case("git~1")
}

pub fn inside(root: &Path, path: &str) -> bool {
    let mut at = root.to_path_buf();
    for part in Path::new(path).components() {
        let Component::Normal(name) = part else {
            return false;
        };
        if git_name(&name.to_string_lossy()) {
            return false;
        }
        at.push(name);
        if std::fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
            return false;
        }
    }
    !path.is_empty()
}

fn in_git(root: &Path, content: &Content) -> Option<String> {
    let held = |id: &&String| {
        let code = cmd::output_codes(root, &["cat-file", "-e", id], &[0, 1, 128]);
        code.is_ok_and(|(code, _)| code == 0)
    };
    content.ids.iter().find(held).cloned()
}

fn differs(disk: &Content, kept: &Content) -> bool {
    let compared = !disk.ids.is_empty() && !kept.ids.is_empty();
    disk.unreadable() || (compared && !disk.same(kept))
}

struct Seen<'a> {
    owner: &'a str,
    stamp: Stamp,
}

pub fn check(root: &Path, plan: &Plan, known: &Known) -> GitResult<HashMap<String, Ready>> {
    let mut names = Names::default();
    let mut by_lower: HashMap<String, Vec<&str>> = HashMap::new();
    for path in plan.expected.keys().chain(known.files.keys()) {
        by_lower.entry(path.to_lowercase()).or_default().push(path);
    }
    let targets = plan.writes.iter().map(|(p, _)| p).chain(&plan.deletes);
    let mut seen: Vec<(&str, Seen)> = Vec::new();
    for path in targets.filter(|p| inside(root, p)) {
        let stamp = look(root, path);
        let mut owner = path.as_str();
        if stamp != Stamp::Nothing && !names.exact(root, path) {
            let twins = by_lower.get(&path.to_lowercase()).into_iter().flatten();
            let mut twins = twins.filter(|p| **p != path.as_str());
            owner = twins.find(|p| names.exact(root, p)).unwrap_or(&owner);
        }
        seen.push((path, Seen { owner, stamp }));
    }
    let tracked = |owner: &str| known.files.get(owner).filter(|f| !f.ignored);
    let mut hashed = HashSet::new();
    let wanted = seen
        .iter()
        .filter(|(_, s)| matches!(s.stamp, Stamp::File(..)))
        .filter(|(_, s)| hashed.insert(s.owner))
        .map(|(_, s)| Wanted {
            path: s.owner.to_string(),
            stamp: s.stamp,
            disk_blob: None,
        })
        .collect();
    let disk = history_read::read_all(root, wanted)?;
    let mut ready = HashMap::new();
    for (path, s) in seen {
        let of_known = known.files.get(s.owner).map(|f| &f.content);
        let Some(expected) = plan.expected.get(s.owner).or(of_known) else {
            continue;
        };
        let holds = match (tracked(s.owner), s.stamp) {
            (Some(f), stamp) => {
                let on_disk = disk.get(s.owner).map(|(c, _)| c);
                f.stamp.same(stamp) && !on_disk.is_some_and(|c| differs(c, &f.content))
            }
            (None, Stamp::Nothing) => expected.is_absent(),
            (None, _) => disk.get(s.owner).is_some_and(|(c, _)| c.same(expected)),
        };
        if !holds {
            continue;
        }
        let mut before = plan.expected.get(path).unwrap_or(expected).clone();
        if matches!(expected.data, Data::Missing(_)) && !plan.lost.contains(s.owner) {
            let Some(id) = in_git(root, expected) else {
                continue;
            };
            if s.owner == path {
                before = Content::stored(id);
            }
        }
        let found = Ready {
            before,
            stamp: s.stamp,
            other_case: s.owner != path,
        };
        ready.insert(path.to_string(), found);
    }
    Ok(ready)
}
