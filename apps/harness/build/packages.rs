use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

const LISTS: [&str; 2] = ["dependencies", "devDependencies"];

fn read(file: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(file).ok()?).ok()
}

fn is_exact(version: &str) -> bool {
    version.starts_with(|first: char| first.is_ascii_digit())
}

fn place_of(folder: &Path, key: &str) -> PathBuf {
    let mut place = folder.to_path_buf();
    let mut is_in_scope = false;
    for part in key.split('/') {
        if !is_in_scope {
            place.push("node_modules");
        }
        place.push(part);
        is_in_scope = part.starts_with('@');
    }
    place
}

fn installed(folder: &Path, key: &str) -> Option<String> {
    let package = read(&place_of(folder, key).join("package.json"))?;
    package["version"].as_str().map(str::to_string)
}

fn wanted(folder: &Path) -> Vec<(String, String)> {
    let package = read(&folder.join("package.json")).unwrap_or_default();
    let lists = LISTS.iter().filter_map(|list| package[*list].as_object());
    let named = lists.flatten().filter_map(|(name, version)| {
        let version = version.as_str()?;
        Some((name.clone(), version.to_string()))
    });
    named.collect()
}

struct Locked {
    key: String,
    version: String,
    left_alone: Option<String>,
}

fn locked(line: &str) -> Option<Locked> {
    let entry = format!("{{{}}}", line.trim().trim_end_matches(','));
    let entry: Map<String, Value> = serde_json::from_str(&entry).ok()?;
    let (key, held) = entry.into_iter().next()?;
    let (name, version) = held.get(0)?.as_str()?.rsplit_once('@')?;
    let version = version.to_string();
    let says = |what: &str| held.get(2).is_some_and(|about| about.get(what).is_some());
    let left_alone = if says("os") || says("cpu") {
        Some(format!("{key}/"))
    } else {
        let above = key.strip_suffix(name).filter(|_| says("bundled"));
        above.map(str::to_string)
    };
    Some(Locked {
        key,
        version,
        left_alone,
    })
}

pub fn outdated(folder: &Path) -> Option<String> {
    for (name, version) in wanted(folder) {
        let is_right = |there: String| !is_exact(&version) || there == version;
        if !installed(folder, &name).is_some_and(is_right) {
            return Some(name);
        }
    }
    let lock = fs::read_to_string(folder.join("bun.lock")).unwrap_or_default();
    let all: Vec<Locked> = lock.lines().filter_map(locked).collect();
    let left_alone: Vec<&String> = all.iter().filter_map(|l| l.left_alone.as_ref()).collect();
    let is_changed = |held: &&Locked| {
        let key = format!("{}/", held.key);
        let is_ours = !left_alone.iter().any(|above| key.starts_with(*above));
        let there = installed(folder, &held.key).filter(|_| is_ours);
        is_exact(&held.version) && there.is_some_and(|there| there != held.version)
    };
    all.iter().find(is_changed).map(|held| held.key.clone())
}
