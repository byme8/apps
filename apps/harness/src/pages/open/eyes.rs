use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::follow::{BETWEEN_LOOKS, Found, Look, Stamp, World};
use super::{Asked, Reading, read};
use crate::pages::pack::source::Unread;
use crate::pages::serve::Shelf;

const MOST_AT_ONCE: usize = 200;

pub struct Eyes<T> {
    pub asked: Asked,
    pub shelf: Shelf,
    pub stop: Arc<AtomicBool>,
    pub tell: T,
    known: Look,
    next: usize,
    started: Instant,
    has_waited: bool,
}

#[cfg(unix)]
fn number(about: &fs::Metadata) -> u64 {
    std::os::unix::fs::MetadataExt::ino(about)
}

#[cfg(not(unix))]
fn number(_: &fs::Metadata) -> u64 {
    0
}

fn stamp(path: &Path) -> Option<Stamp> {
    let about = fs::metadata(path).ok()?;
    Some(Stamp {
        size: about.len(),
        written: about.modified().ok(),
        file: number(&about),
    })
}

impl<T> Eyes<T> {
    pub fn new(asked: Asked, shelf: Shelf, stop: Arc<AtomicBool>, tell: T) -> Self {
        Self {
            asked,
            shelf,
            stop,
            tell,
            known: BTreeMap::new(),
            next: 0,
            started: Instant::now(),
            has_waited: false,
        }
    }
}

impl<T: FnMut(Found)> World for Eyes<T> {
    fn look(&mut self) -> Look {
        let source = self.asked.path();
        let count = self.known.len();
        let turn = self.next..self.next + MOST_AT_ONCE;
        self.next = if turn.end >= count { 0 } else { turn.end };
        for (at, (file, known)) in self.known.iter_mut().enumerate() {
            if *file == source || turn.contains(&at) {
                *known = stamp(file);
            }
        }
        self.known.clone()
    }

    fn watch(&mut self, files: BTreeSet<PathBuf>) {
        self.next = 0;
        self.known = files
            .into_iter()
            .map(|file| {
                let stamp = stamp(&file);
                (file, stamp)
            })
            .collect();
    }

    fn read(&mut self) -> Result<Reading, Unread> {
        read(&self.asked, self.shelf.place(), &self.stop)
    }

    fn tell(&mut self, found: Found) {
        if !self.stop.load(Ordering::Relaxed) {
            (self.tell)(found);
        }
    }

    fn wait(&mut self) -> Option<Duration> {
        if std::mem::replace(&mut self.has_waited, true) {
            std::thread::sleep(BETWEEN_LOOKS);
        }
        (!self.stop.load(Ordering::Relaxed)).then(|| self.started.elapsed())
    }
}
