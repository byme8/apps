mod copying;
mod crashes;
#[cfg(target_os = "macos")]
mod disks;
mod starts;

use std::fs;
use std::path::{Path, PathBuf};

use super::{MARK, Refusal, folder, ready};
use crate::instance::hold;
use crate::store::tests::counting::count;
use crate::store::tests::published::last;
use crate::store::tests::support::Scratch;

const COPY: &str = "harness-before-web";

fn filled(scratch: &Scratch) -> PathBuf {
    let data = scratch.file("harness");
    fs::create_dir(&data).expect("a data folder");
    last::write(&data);
    data
}

fn start(data: &Path) -> Result<(), Refusal> {
    ready(data, &hold(data))
}

fn names(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).expect("a folder").flatten();
    let mut names: Vec<String> = entries
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn bytes(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let items = folder::items(folder).expect("a readable folder");
    let paths = items.into_iter().map(|item| item.path);
    paths
        .map(|path| {
            let bytes = fs::read(folder.join(&path)).unwrap_or_default();
            (path, bytes)
        })
        .collect()
}

fn mark(data: &Path) -> String {
    fs::read_to_string(data.join(MARK)).expect("the mark")
}

fn count_of(folder: &Path) -> Vec<String> {
    let scratch = Scratch::new();
    let own = scratch.file("counted");
    fs::create_dir(&own).expect("a folder to count");
    for (path, bytes) in bytes(folder) {
        if folder.join(&path).is_dir() {
            fs::create_dir(own.join(path)).expect("a folder inside");
        } else {
            fs::write(own.join(path), bytes).expect("a file inside");
        }
    }
    count(&own)
}
