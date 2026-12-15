use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::item::{Item, Target};

#[path = "suite_apps.rs"]
mod suite_apps;

const SKIPPED_NAME: &str = "uninstall";
const MAX_DEPTH: usize = 2;

pub fn scan() -> Vec<Item> {
    let mut items = suite_apps::scan();
    let mut seen: HashSet<String> = HashSet::new();
    let mut roots = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/System/Applications"),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        roots.push(Path::new(&home).join("Applications"));
    }
    let mut bundles = Vec::new();
    for root in roots {
        walk(&root, 0, &mut bundles);
    }
    bundles.sort();
    for path in bundles {
        let Some(name) = path.file_stem().map(|s| s.to_string_lossy().into_owned()) else {
            continue;
        };
        if name.to_lowercase().contains(SKIPPED_NAME) {
            continue;
        }
        push_unique(
            &mut items,
            &mut seen,
            Item {
                name,
                target: Target::App {
                    path: path.to_string_lossy().into_owned(),
                },
            },
        );
    }
    items
}

fn push_unique(items: &mut Vec<Item>, seen: &mut HashSet<String>, item: Item) {
    if seen.insert(item.name.to_lowercase()) {
        items.push(item);
    }
}

fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > MAX_DEPTH {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
        if !is_dir {
            continue;
        }
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("app"))
        {
            out.push(path);
        } else {
            walk(&path, depth + 1, out);
        }
    }
}

#[cfg(test)]
#[path = "apps_tests.rs"]
mod tests;
