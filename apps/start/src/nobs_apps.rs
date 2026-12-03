use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::Deserialize;

use crate::item::{Item, Target};

const SKIPPED_PROJECTS: [&str; 2] = ["Core", "Start"];
const ROOT_ENV: &str = "NOBS_ROOT";
const MANIFEST: &str = "projects.json";

#[derive(Deserialize)]
struct Project {
    name: String,
}

pub fn scan() -> Vec<Item> {
    match find_root() {
        Some(root) => scan_root(&root),
        None => Vec::new(),
    }
}

fn scan_root(root: &Path) -> Vec<Item> {
    let Ok(text) = std::fs::read_to_string(root.join(MANIFEST)) else {
        return Vec::new();
    };
    let Ok(projects) = serde_json::from_str::<Vec<Project>>(&text) else {
        return Vec::new();
    };
    projects
        .iter()
        .filter(|p| !SKIPPED_PROJECTS.contains(&p.name.as_str()))
        .filter_map(|p| item_for(&root.join(&p.name), &p.name))
        .collect()
}

fn find_root() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(ROOT_ENV).map(PathBuf::from) {
        return dir.join(MANIFEST).is_file().then_some(dir);
    }
    let exe = std::env::current_exe().ok()?;
    exe.ancestors()
        .skip(1)
        .find(|d| d.join(MANIFEST).is_file())
        .map(Path::to_path_buf)
}

fn item_for(dir: &Path, folder: &str) -> Option<Item> {
    if !dir.is_dir() {
        return None;
    }
    let package = package_name(&dir.join("Cargo.toml"))?;
    let name = split_camel(folder);
    let exe = installed_exe(&name, &package)
        .or_else(|| newest_exe(dir, &package))
        .map(|p| p.to_string_lossy().into_owned());
    Some(Item {
        name,
        target: Target::NobsApp {
            dir: dir.to_string_lossy().into_owned(),
            exe,
        },
    })
}

fn package_name(manifest: &Path) -> Option<String> {
    let text = std::fs::read_to_string(manifest).ok()?;
    let mut in_package = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_package = line == "[package]";
        } else if in_package && let Some(rest) = line.strip_prefix("name") {
            let value = rest.trim_start().strip_prefix('=')?.trim();
            return Some(value.trim_matches('"').to_string());
        }
    }
    None
}

fn installed_exe(name: &str, package: &str) -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let home = std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Applications"));
    [Some(PathBuf::from("/Applications")), home]
        .into_iter()
        .flatten()
        .map(|dir| {
            dir.join(format!("NoBS {name}.app"))
                .join("Contents")
                .join("MacOS")
                .join(package)
        })
        .find(|exe| exe.is_file())
}

fn newest_exe(dir: &Path, package: &str) -> Option<PathBuf> {
    let bin = format!("{package}{}", std::env::consts::EXE_SUFFIX);
    ["release", "debug"]
        .iter()
        .map(|profile| dir.join("target").join(profile).join(&bin))
        .filter_map(|path| {
            let modified: SystemTime = std::fs::metadata(&path).ok()?.modified().ok()?;
            Some((modified, path))
        })
        .max_by_key(|(modified, _)| *modified)
        .map(|(_, path)| bundled_or(path, &bin))
}

fn bundled_or(exe: PathBuf, bin: &str) -> PathBuf {
    let bundled = exe
        .with_file_name(format!("{bin}.app"))
        .join("Contents")
        .join("MacOS")
        .join(bin);
    let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let fresh = matches!((modified(&bundled), modified(&exe)), (Some(b), Some(e)) if b >= e);
    if cfg!(target_os = "macos") && fresh {
        bundled
    } else {
        exe
    }
}

fn split_camel(name: &str) -> String {
    let mut out = String::new();
    let mut prev: Option<char> = None;
    for c in name.chars() {
        if c.is_uppercase() && prev.is_some_and(|p| p.is_lowercase() || p.is_ascii_digit()) {
            out.push(' ');
        }
        out.push(c);
        prev = Some(c);
    }
    out
}

#[cfg(test)]
#[path = "nobs_apps_tests.rs"]
mod tests;
