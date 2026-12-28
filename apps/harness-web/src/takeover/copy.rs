use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use super::folder::{self, Item, Kind};
use super::{Free, Refusal, system};
use crate::state_file;

const SUFFIX: &str = "-before-web";
const UNFINISHED: &str = ".partial";
const ROOM: u64 = 64 * 1024 * 1024;

struct Place {
    parent: PathBuf,
    name: String,
}

impl Place {
    fn beside(data: &Path) -> Result<Self, Refusal> {
        let name = data.file_name().and_then(|name| name.to_str());
        let (Some(name), Some(parent)) = (name, data.parent()) else {
            return Err(Refusal::NoPlace(data.to_path_buf()));
        };
        Ok(Self {
            parent: parent.to_path_buf(),
            name: format!("{name}{SUFFIX}"),
        })
    }

    fn named(&self, number: u32) -> String {
        match number {
            1 => self.name.clone(),
            _ => format!("{}-{number}", self.name),
        }
    }

    fn unfinished(&self) -> PathBuf {
        self.parent.join(format!("{}{UNFINISHED}", self.name))
    }
}

fn is_there(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn remove_unfinished(path: &Path) -> Result<(), Refusal> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Ok(about) if about.is_dir() => {
            fs::remove_dir_all(path).map_err(|_| Refusal::InTheWay(path.to_path_buf()))
        }
        _ => Err(Refusal::InTheWay(path.to_path_buf())),
    }
}

fn copy_item(item: &Item, data: &Path, to: &Path) -> io::Result<()> {
    let (from, to) = (data.join(&item.path), to.join(&item.path));
    match item.kind {
        Kind::Folder => state_file::private_dir(&to),
        Kind::Link => system::link(&fs::read_link(from)?, &to),
        Kind::File(_) => {
            fs::copy(&from, &to)?;
            system::push(&File::open(&to)?)
        }
    }
}

fn copy_all(items: &[Item], data: &Path, to: &Path) -> Result<(), Refusal> {
    state_file::private_dir(to).map_err(|e| Refusal::of_copy(Path::new(""), e))?;
    for item in items {
        copy_item(item, data, to).map_err(|e| Refusal::of_copy(&item.path, e))?;
        if matches!(item.kind, Kind::File(_)) {
            system::reached("file");
        }
    }
    let folders = items.iter().filter(|item| item.kind == Kind::Folder);
    for path in folders
        .map(|item| item.path.as_path())
        .chain([Path::new("")])
    {
        let pushed = File::open(to.join(path)).and_then(|folder| folder.sync_all());
        pushed.map_err(|e| Refusal::of_copy(path, e))?;
    }
    if folder::is_equal(&folder::items(data)?, data, to)? {
        Ok(())
    } else {
        Err(Refusal::Changed)
    }
}

fn check_room(needed: u64, parent: &Path, free: Free) -> Result<(), Refusal> {
    let needed = needed.saturating_add(ROOM);
    match free(parent) {
        Ok(Some(free)) if free < needed => Err(Refusal::NoRoom { needed, free }),
        Ok(_) => Ok(()),
        Err(e) => Err(Refusal::of_copy(Path::new(""), e)),
    }
}

fn publish(unfinished: &Path, place: &Place, mut number: u32) -> io::Result<String> {
    loop {
        let name = place.named(number);
        match system::rename_to_new(unfinished, &place.parent.join(&name)) {
            Err(e) if e.kind() == ErrorKind::AlreadyExists => number += 1,
            Err(e) => return Err(e),
            Ok(()) => {
                system::reached("renamed");
                File::open(&place.parent)?.sync_all()?;
                return Ok(name);
            }
        }
    }
}

pub fn kept(data: &Path, items: &[Item], free: Free) -> Result<String, Refusal> {
    let place = Place::beside(data)?;
    let unfinished = place.unfinished();
    remove_unfinished(&unfinished)?;
    let mut number = 1;
    while is_there(&place.parent.join(place.named(number))) {
        let name = place.named(number);
        if folder::is_equal(items, data, &place.parent.join(&name)).unwrap_or(false) {
            let pushed = File::open(&place.parent).and_then(|parent| parent.sync_all());
            pushed.map_err(|e| Refusal::of_copy(Path::new(""), e))?;
            return Ok(name);
        }
        number += 1;
    }
    check_room(folder::size(items), &place.parent, free)?;
    let copied = copy_all(items, data, &unfinished).and_then(|()| {
        system::reached("compared");
        publish(&unfinished, &place, number).map_err(|e| Refusal::of_copy(Path::new(""), e))
    });
    if copied.is_err() {
        let _ = remove_unfinished(&unfinished);
    }
    copied
}
