use std::collections::{BTreeMap, HashMap, HashSet};

use crate::git::changes::FileChange;
use crate::git::merge::Conflict;

pub const CONFLICTS_KEY: &str = "\0conflicts";
pub const CHANGES_KEY: &str = "\0changes";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Conflicts,
    Changes,
}

#[derive(Clone, Debug)]
pub enum Row {
    Section {
        group: Group,
        count: usize,
        open: bool,
    },
    Folder {
        key: String,
        name: String,
        depth: usize,
        open: bool,
    },
    File {
        group: Group,
        path: String,
        name: String,
        depth: usize,
        status: char,
        conflict: bool,
    },
    Note(String),
}

#[derive(Default)]
struct Dir {
    dirs: BTreeMap<String, Dir>,
    files: Vec<usize>,
}

fn build(files: &[FileChange], skip: &HashSet<&str>) -> Dir {
    let mut root = Dir::default();
    for (i, f) in files.iter().enumerate() {
        if skip.contains(f.path.as_str()) {
            continue;
        }
        let mut parts: Vec<&str> = f.path.split('/').collect();
        parts.pop();
        let mut dir = &mut root;
        for part in parts {
            dir = dir.dirs.entry(part.to_string()).or_default();
        }
        dir.files.push(i);
    }
    root
}

struct Emit<'a> {
    files: &'a [FileChange],
    conflicts: &'a HashSet<&'a str>,
    collapsed: &'a HashSet<String>,
    out: Vec<Row>,
}

impl Emit<'_> {
    fn dir(&mut self, dir: &Dir, prefix: &str, depth: usize) {
        for (name, sub) in &dir.dirs {
            let (mut label, mut node) = (name.clone(), sub);
            while node.files.is_empty() && node.dirs.len() == 1 {
                let (next, child) = node.dirs.iter().next().expect("one entry");
                label = format!("{label}/{next}");
                node = child;
            }
            let key = format!("{prefix}{label}/");
            let open = !self.collapsed.contains(&key);
            self.out.push(Row::Folder {
                key: key.clone(),
                name: label,
                depth,
                open,
            });
            if open {
                self.dir(node, &key, depth + 1);
            }
        }
        let mut files: Vec<&FileChange> = dir.files.iter().map(|&i| &self.files[i]).collect();
        files.sort_by_key(|f| f.path.to_lowercase());
        for f in files {
            self.out.push(Row::File {
                group: Group::Changes,
                path: f.path.clone(),
                name: f.path.rsplit('/').next().unwrap_or(&f.path).to_string(),
                depth,
                status: f.status,
                conflict: self.conflicts.contains(f.path.as_str()),
            });
        }
    }
}

pub fn rows(
    files: Option<&[FileChange]>,
    conflicts: &[Conflict],
    collapsed: &HashSet<String>,
) -> Vec<Row> {
    let mut out = Vec::new();
    if !conflicts.is_empty() {
        let open = !collapsed.contains(CONFLICTS_KEY);
        out.push(Row::Section {
            group: Group::Conflicts,
            count: conflicts.len(),
            open,
        });
        if open {
            let status: HashMap<&str, char> = files
                .unwrap_or_default()
                .iter()
                .map(|f| (f.path.as_str(), f.status))
                .collect();
            let mut sorted: Vec<&Conflict> = conflicts.iter().collect();
            sorted.sort_by_key(|c| c.path.to_lowercase());
            for c in sorted {
                let status = status.get(c.path.as_str()).copied().unwrap_or('U');
                out.push(Row::File {
                    group: Group::Conflicts,
                    path: c.path.clone(),
                    name: c.path.clone(),
                    depth: 0,
                    status,
                    conflict: true,
                });
            }
        }
    }
    let Some(files) = files else { return out };
    let names: HashSet<&str> = conflicts.iter().map(|c| c.path.as_str()).collect();
    let count = files
        .iter()
        .filter(|f| !names.contains(f.path.as_str()))
        .count();
    let open = !collapsed.contains(CHANGES_KEY);
    out.push(Row::Section {
        group: Group::Changes,
        count,
        open,
    });
    if !open {
        return out;
    }
    if count == 0 {
        let note = if files.is_empty() {
            "No files differ."
        } else {
            "Every changed file would conflict."
        };
        out.push(Row::Note(note.into()));
        return out;
    }
    let mut emit = Emit {
        files,
        conflicts: &names,
        collapsed,
        out,
    };
    emit.dir(&build(files, &names), "", 0);
    emit.out
}

pub fn status_name(status: char) -> &'static str {
    match status {
        'A' => "Added",
        'D' => "Deleted",
        'M' => "Modified",
        'R' => "Renamed",
        'C' => "Copied",
        'T' => "Type changed",
        'U' => "Unmerged",
        _ => "Changed",
    }
}
