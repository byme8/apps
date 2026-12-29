use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::state_file;
use crate::thread::ThreadId;

const FOLDER: &str = "pages";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PageFile {
    pub thread: ThreadId,
    pub entry: u64,
}

impl PageFile {
    fn name(self) -> String {
        format!("{}-{}.html", self.thread.0, self.entry)
    }

    fn named(name: &str) -> Option<Self> {
        let stem = name.strip_suffix(".html")?;
        let (thread, entry) = stem.split_once('-')?;
        let file = Self {
            thread: ThreadId(thread.parse().ok()?),
            entry: entry.parse().ok()?,
        };
        (file.name() == name).then_some(file)
    }

    pub fn path(self, data: &Path) -> PathBuf {
        data.join(FOLDER).join(self.name())
    }
}

pub fn write(data: &Path, file: PageFile, html: &[u8]) -> io::Result<()> {
    state_file::private_dir(&data.join(FOLDER))?;
    let path = file.path(data);
    let fresh = path.with_extension("tmp");
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    let mut opened = state_file::private_file(&mut options).open(&fresh)?;
    let written = opened.write_all(html).and_then(|()| opened.sync_all());
    drop(opened);
    let kept = written.and_then(|()| fs::rename(&fresh, &path));
    if kept.is_err() {
        let _ = fs::remove_file(&fresh);
    }
    kept
}

pub fn copy(data: &Path, from: PageFile, to: PageFile) -> io::Result<()> {
    state_file::copy_kept(&from.path(data), &to.path(data))
}

pub fn delete(data: &Path, file: PageFile) -> io::Result<()> {
    match fs::remove_file(file.path(data)) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

fn names(data: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(data.join(FOLDER)) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries?,
    };
    let names = entries.map(|entry| entry.map(|entry| entry.file_name().into_string().ok()));
    names.filter_map(Result::transpose).collect()
}

pub(super) fn all_in(data: &Path) -> Vec<PageFile> {
    let names = names(data).unwrap_or_default();
    names
        .iter()
        .filter_map(|name| PageFile::named(name))
        .collect()
}

pub(super) fn delete_of(data: &Path, thread: u64) -> io::Result<()> {
    let own = format!("{thread}-");
    for name in names(data)?.iter().filter(|name| name.starts_with(&own)) {
        fs::remove_file(data.join(FOLDER).join(name))?;
    }
    Ok(())
}

pub(super) fn delete_unfinished(data: &Path) {
    for name in names(data).unwrap_or_default() {
        if name.ends_with(".tmp") {
            let _ = fs::remove_file(data.join(FOLDER).join(name));
        }
    }
}
