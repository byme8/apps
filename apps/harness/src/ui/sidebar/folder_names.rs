use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Component, MAIN_SEPARATOR_STR, Path};

use gpui::SharedString;

pub type Names<'a> = HashMap<&'a Path, SharedString>;

pub fn folder_name(folder: &Path) -> SharedString {
    last_parts(folder, 1).into()
}

fn parts(folder: &Path) -> Vec<&OsStr> {
    folder
        .components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name),
            _ => None,
        })
        .collect()
}

fn last_parts(folder: &Path, count: usize) -> String {
    let parts = parts(folder);
    if parts.is_empty() {
        return folder.display().to_string();
    }
    let shown: Vec<_> = parts[parts.len().saturating_sub(count)..]
        .iter()
        .map(|part| part.to_string_lossy())
        .collect();
    shown.join(MAIN_SEPARATOR_STR)
}

pub fn folder_names<'a>(folders: impl Iterator<Item = &'a Path>) -> Names<'a> {
    let mut depths: HashMap<&Path, usize> = folders.map(|folder| (folder, 1)).collect();
    loop {
        let mut sharing: HashMap<String, usize> = HashMap::new();
        for (folder, depth) in &depths {
            *sharing.entry(last_parts(folder, *depth)).or_default() += 1;
        }
        let mut grown = false;
        for (folder, depth) in &mut depths {
            let is_shared = sharing[&last_parts(folder, *depth)] > 1;
            if is_shared && *depth < parts(folder).len() {
                *depth += 1;
                grown = true;
            }
        }
        if !grown {
            break;
        }
    }
    depths
        .into_iter()
        .map(|(folder, depth)| (folder, last_parts(folder, depth).into()))
        .collect()
}
