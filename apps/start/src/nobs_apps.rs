use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::item::{Item, Target};

const SKIPPED_APPS: [&str; 1] = ["start"];
const ROOT_ENV: &str = "NOBS_ROOT";
const APPS_DIR: &str = "apps";

pub fn scan() -> Vec<Item> {
    match find_root() {
        Some(root) => scan_root(&root),
        None => Vec::new(),
    }
}

fn scan_root(root: &Path) -> Vec<Item> {
    let Ok(entries) = std::fs::read_dir(root.join(APPS_DIR)) else {
        return Vec::new();
    };
    let mut folders: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|f| !SKIPPED_APPS.contains(&f.as_str()))
        .collect();
    folders.sort();
    let target = root.join("target");
    folders
        .iter()
        .filter_map(|f| item_for(&root.join(APPS_DIR).join(f), f, &target))
        .collect()
}

fn is_root(dir: &Path) -> bool {
    dir.join("Cargo.toml").is_file() && dir.join(APPS_DIR).is_dir()
}

fn find_root() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(ROOT_ENV).map(PathBuf::from) {
        return is_root(&dir).then_some(dir);
    }
    let exe = std::env::current_exe().ok()?;
    exe.ancestors()
        .skip(1)
        .find(|d| is_root(d))
        .map(Path::to_path_buf)
}

fn item_for(dir: &Path, folder: &str, target: &Path) -> Option<Item> {
    let package = package_name(&dir.join("Cargo.toml"))?;
    let name = display_name(folder);
    let exe = installed_exe(&name, &package)
        .or_else(|| newest_exe(target, &package))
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

fn newest_exe(target: &Path, package: &str) -> Option<PathBuf> {
    let bin = format!("{package}{}", std::env::consts::EXE_SUFFIX);
    ["release", "debug"]
        .iter()
        .map(|profile| target.join(profile).join(&bin))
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

fn display_name(folder: &str) -> String {
    folder
        .split('-')
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().chain(chars).collect::<String>())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
#[path = "nobs_apps_tests.rs"]
mod tests;
