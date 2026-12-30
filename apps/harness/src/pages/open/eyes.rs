use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::follow::{BETWEEN_LOOKS, Found, Look, Missed, Stamp, World, follow};
use super::{Asked, Reading, read};
use crate::pages::pack::source::Unread;
use crate::pages::serve::Shelf;

const MOST_AT_ONCE: usize = 200;

pub trait Source {
    type Read;
    const LONGEST_UNREST: Option<Duration>;

    fn path(&self) -> PathBuf;
    fn read(&self, stop: &AtomicBool) -> Result<Self::Read, Missed>;
    fn beside(read: &Self::Read) -> BTreeSet<PathBuf>;
}

pub struct PageSource {
    pub asked: Asked,
    pub shelf: Shelf,
}

impl Source for PageSource {
    type Read = Reading;
    const LONGEST_UNREST: Option<Duration> = None;

    fn path(&self) -> PathBuf {
        self.asked.path()
    }

    fn read(&self, stop: &AtomicBool) -> Result<Reading, Missed> {
        read(&self.asked, self.shelf.place(), stop).map_err(Missed::from)
    }

    fn beside(read: &Reading) -> BTreeSet<PathBuf> {
        read.watched.clone()
    }
}

impl From<Unread> for Missed {
    fn from(why: Unread) -> Self {
        match why {
            Unread::Missing(_) => Self::Gone,
            why => Self::Refused(why.to_user()),
        }
    }
}

pub struct Eyes<S, T> {
    source: S,
    stop: Arc<AtomicBool>,
    tell: T,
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

impl<S: Source, T: FnMut(Found<S::Read>)> Eyes<S, T> {
    pub fn new(source: S, stop: Arc<AtomicBool>, tell: T) -> Self {
        Self {
            source,
            stop,
            tell,
            known: BTreeMap::new(),
            next: 0,
            started: Instant::now(),
            has_waited: false,
        }
    }

    pub fn follow(mut self) {
        let path = self.source.path();
        follow(&mut self, &path);
    }
}

impl<S: Source, T: FnMut(Found<S::Read>)> World for Eyes<S, T> {
    type Read = S::Read;
    const LONGEST_UNREST: Option<Duration> = S::LONGEST_UNREST;

    fn look(&mut self) -> Look {
        let source = self.source.path();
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

    fn read(&mut self) -> Result<S::Read, Missed> {
        self.source.read(&self.stop)
    }

    fn beside(read: &S::Read) -> BTreeSet<PathBuf> {
        S::beside(read)
    }

    fn tell(&mut self, found: Found<S::Read>) {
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
