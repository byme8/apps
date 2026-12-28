use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use super::Talk;
use crate::desk::{Note, aside};
use crate::files::list::{Listing, list};
use crate::files::rank::rank;
use crate::link::compose::message_box::{FilesState, FoundFiles};

const FRESH_FOR: Duration = Duration::from_secs(10);

struct Asked {
    number: u32,
    typed: String,
}

#[derive(Default)]
pub struct Files {
    listing: Option<Arc<Listing>>,
    read_at: Option<Instant>,
    is_reading: bool,
    asked: Option<Asked>,
    found: Option<FoundFiles>,
    latest: Arc<AtomicU64>,
}

impl Files {
    fn is_stale(&self) -> bool {
        let is_fresh = self.read_at.is_some_and(|at| at.elapsed() < FRESH_FOR);
        !self.is_reading && !is_fresh
    }

    fn count(&self) -> u64 {
        self.latest.fetch_add(1, Ordering::Relaxed) + 1
    }
}

fn ranked(listing: &Listing, asked: &Asked) -> FoundFiles {
    let paths = rank(&listing.files, &asked.typed).into_iter();
    let paths = paths.filter_map(|at| listing.files.get(at));
    FoundFiles {
        number: asked.number,
        state: FilesState::Ready,
        paths: paths.cloned().collect(),
        is_capped: listing.capped,
    }
}

impl Talk {
    pub(super) fn search_files(&mut self, number: u32, typed: String) {
        self.files.asked = Some(Asked { number, typed });
        if self.files.listing.is_none() {
            self.files.found = Some(FoundFiles {
                number,
                state: FilesState::Reading,
                paths: Vec::new(),
                is_capped: false,
            });
        }
        if self.files.is_stale() {
            self.read_files();
        }
        self.rank_files();
    }

    pub fn forget_search(&mut self) {
        self.files.count();
        self.files.asked = None;
        self.files.found = None;
    }

    fn read_files(&mut self) {
        self.files.is_reading = true;
        let (folder, thread) = (self.folder.clone(), self.thread.id);
        let inbox = self.inbox.clone();
        aside("harness-files", move || {
            let listing = Arc::new(list(&folder));
            let _ = inbox.send(Note::FilesRead {
                thread,
                folder,
                listing,
            });
        });
    }

    fn rank_files(&self) {
        let files = &self.files;
        let (Some(asked), Some(listing)) = (&files.asked, files.listing.clone()) else {
            return;
        };
        let asked = Asked {
            number: asked.number,
            typed: asked.typed.clone(),
        };
        let (count, latest) = (files.count(), files.latest.clone());
        let (thread, inbox) = (self.thread.id, self.inbox.clone());
        aside("harness-rank", move || {
            let is_latest = || latest.load(Ordering::Relaxed) == count;
            if !is_latest() {
                return;
            }
            let found = ranked(&listing, &asked);
            if is_latest() {
                let _ = inbox.send(Note::Found { thread, found });
            }
        });
    }

    pub fn files_read(&mut self, folder: &Path, listing: Arc<Listing>) {
        if *folder != self.folder {
            return;
        }
        self.files.listing = Some(listing);
        self.files.read_at = Some(Instant::now());
        self.files.is_reading = false;
        self.rank_files();
    }

    pub fn files_found(&mut self, found: FoundFiles) {
        let asked = self.files.asked.as_ref();
        if asked.is_some_and(|asked| asked.number == found.number) {
            self.files.found = Some(found);
        }
    }

    pub fn found_files(&self) -> Option<FoundFiles> {
        self.files.found.clone()
    }
}
