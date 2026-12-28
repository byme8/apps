use std::ffi::OsStr;
use std::fs::{self, File, Metadata};
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

use super::{MARK, Refusal};

const OWN: [&str; 3] = ["server", "threads.lock", "harness.db.lock"];
const REWRITTEN: [&str; 2] = [MARK, "instance.json"];
const CHUNK: usize = 256 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    File(u64),
    Folder,
    Link,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub path: PathBuf,
    pub kind: Kind,
}

fn is_of_this_start(name: &OsStr) -> bool {
    let name = name.to_string_lossy();
    OWN.contains(&&*name) || REWRITTEN.iter().any(|own| name.starts_with(own))
}

fn kind_of(about: &Metadata) -> Option<Kind> {
    let kind = about.file_type();
    if kind.is_symlink() {
        Some(Kind::Link)
    } else if kind.is_dir() {
        Some(Kind::Folder)
    } else if kind.is_file() {
        Some(Kind::File(about.len()))
    } else {
        None
    }
}

fn gather(root: &Path, inside: &Path, items: &mut Vec<Item>) -> Result<(), Refusal> {
    let failed = |path: &Path| {
        let name = path.to_path_buf();
        move |error| Refusal::Unreadable { name, error }
    };
    for entry in fs::read_dir(root.join(inside)).map_err(failed(inside))? {
        let name = entry.map_err(failed(inside))?.file_name();
        let path = inside.join(&name);
        if inside.as_os_str().is_empty() && is_of_this_start(&name) {
            continue;
        }
        let about = fs::symlink_metadata(root.join(&path)).map_err(failed(&path))?;
        let kind = kind_of(&about).ok_or_else(|| Refusal::Strange {
            name: path.clone(),
            folder: root.to_path_buf(),
        })?;
        items.push(Item {
            path: path.clone(),
            kind,
        });
        if kind == Kind::Folder {
            gather(root, &path, items)?;
        }
    }
    Ok(())
}

pub fn items(root: &Path) -> Result<Vec<Item>, Refusal> {
    let mut items = Vec::new();
    gather(root, Path::new(""), &mut items)?;
    items.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(items)
}

pub fn size(items: &[Item]) -> u64 {
    let sizes = items.iter().map(|item| match item.kind {
        Kind::File(length) => length,
        Kind::Folder | Kind::Link => 0,
    });
    sizes.sum()
}

fn next(file: &mut impl Read, chunk: &mut Vec<u8>) -> io::Result<()> {
    chunk.clear();
    file.take(CHUNK as u64).read_to_end(chunk).map(drop)
}

fn has_equal_bytes(one: &Path, other: &Path) -> io::Result<bool> {
    let mut files = (
        BufReader::new(File::open(one)?),
        BufReader::new(File::open(other)?),
    );
    let mut chunks = (Vec::new(), Vec::new());
    loop {
        next(&mut files.0, &mut chunks.0)?;
        next(&mut files.1, &mut chunks.1)?;
        if chunks.0 != chunks.1 {
            return Ok(false);
        }
        if chunks.0.is_empty() {
            return Ok(true);
        }
    }
}

pub fn is_equal(items: &[Item], root: &Path, copy: &Path) -> Result<bool, Refusal> {
    if items != self::items(copy)? {
        return Ok(false);
    }
    for Item { path, kind } in items {
        let (one, other) = (root.join(path), copy.join(path));
        let is_same = match kind {
            Kind::File(_) => has_equal_bytes(&one, &other),
            Kind::Link => fs::read_link(&one).and_then(|to| Ok(to == fs::read_link(&other)?)),
            Kind::Folder => Ok(true),
        };
        let name = || path.clone();
        if !is_same.map_err(|error| Refusal::Unreadable {
            name: name(),
            error,
        })? {
            return Ok(false);
        }
    }
    Ok(true)
}
