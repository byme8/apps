use std::sync::{Arc, OnceLock};

use gpui::{Image, ImageFormat, IntoElement};

use crate::icons;

include!(concat!(env!("OUT_DIR"), "/file_icons_bytes.rs"));

const MAP: &str = include_str!("../assets/file-icons/map.txt");

type Table = Vec<(&'static str, usize)>;

#[derive(Default)]
struct Tables {
    file: usize,
    folder: usize,
    folder_open: Option<usize>,
    names: Table,
    extensions: Table,
    folders: Table,
    folders_open: Table,
}

fn icon_index(id: &str) -> usize {
    ICONS
        .binary_search_by(|(name, _)| name.cmp(&id))
        .unwrap_or_else(|_| panic!("file-icons map names {id}, which is not bundled"))
}

fn parse() -> Tables {
    let mut t = Tables::default();
    for line in MAP.lines().filter(|l| !l.is_empty()) {
        let mut parts = line.splitn(3, '\t');
        let (Some(kind), Some(key), Some(id)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let index = icon_index(id);
        match kind {
            "file" => t.file = index,
            "folder" => t.folder = index,
            "folder-open" => t.folder_open = Some(index),
            "name" => t.names.push((key, index)),
            "ext" => t.extensions.push((key, index)),
            "dir" => t.folders.push((key, index)),
            "dir-open" => t.folders_open.push((key, index)),
            _ => {}
        }
    }
    for table in [
        &mut t.names,
        &mut t.extensions,
        &mut t.folders,
        &mut t.folders_open,
    ] {
        table.sort_unstable_by(|a, b| a.0.cmp(b.0));
    }
    t
}

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(parse)
}

fn find(table: &Table, key: &str) -> Option<usize> {
    table
        .binary_search_by(|(k, _)| (*k).cmp(key))
        .ok()
        .map(|at| table[at].1)
}

fn image(index: usize) -> Arc<Image> {
    static IMAGES: OnceLock<Vec<OnceLock<Arc<Image>>>> = OnceLock::new();
    let images = IMAGES.get_or_init(|| ICONS.iter().map(|_| OnceLock::new()).collect());
    images[index]
        .get_or_init(|| Arc::new(Image::from_bytes(ImageFormat::Svg, ICONS[index].1.to_vec())))
        .clone()
}

fn file_index(name: &str) -> usize {
    let t = tables();
    let name = name.to_lowercase();
    if let Some(index) = find(&t.names, &name) {
        return index;
    }
    name.match_indices('.')
        .find_map(|(at, _)| find(&t.extensions, &name[at + 1..]))
        .unwrap_or(t.file)
}

fn folder_index(name: &str, open: bool) -> usize {
    let t = tables();
    let name = name.to_lowercase();
    let named_open = open.then(|| find(&t.folders_open, &name)).flatten();
    named_open
        .or_else(|| find(&t.folders, &name))
        .or(if open { t.folder_open } else { None })
        .unwrap_or(t.folder)
}

pub fn file_icon(name: &str) -> Arc<Image> {
    image(file_index(name))
}

pub fn folder_icon(name: &str, open: bool) -> Arc<Image> {
    image(folder_index(name, open))
}

pub fn icon(image: Arc<Image>) -> impl IntoElement {
    icons::picture(image)
}

#[cfg(test)]
#[path = "file_icons_tests.rs"]
mod tests;
