use std::fs;
use std::path::Path;
use std::sync::Arc;

use flume::Sender;

use super::queue::Work;
use super::{Storage, Worker};
use crate::state_file;
use crate::store::conversation::{self, Open, Place};
use crate::store::database::{Access, Start};
use crate::store::demand::Demand;
use crate::store::list::change::ListChange;
use crate::store::list::{self, Listed, write};
use crate::store::pages::{self, PageFile};
use crate::store::record::Saved;
use crate::store::trouble::{Doing, Trouble};
use crate::store::{images, now};
use crate::thread::message::ImageFile;

const OLD_FILE: &str = "threads.json";

fn is_old(name: &str) -> bool {
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let Some(rest) = name.strip_prefix(OLD_FILE) else {
        return false;
    };
    let of_process = rest.strip_prefix('.');
    let of_process = of_process.and_then(|rest| rest.strip_suffix(".tmp"));
    rest.is_empty()
        || rest == ".bad"
        || rest.strip_prefix(".bad-").is_some_and(is_number)
        || of_process.is_some_and(is_number)
}

fn delete_old_files(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let is_file = entry.file_type().is_ok_and(|kind| kind.is_file());
        if is_file && is_old(&entry.file_name().to_string_lossy()) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn sweep(open: &Open, folder: &Path, found: &[ImageFile], listed: &Listed) {
    let Ok(view) = open.view() else {
        return;
    };
    for file in found
        .iter()
        .filter(|file| !listed.pictures.contains(&file.0))
    {
        if !conversation::shows_picture(&view, &file.0).unwrap_or(true) {
            let _ = images::delete(folder, file);
        }
    }
}

fn sweep_pages(open: &Open, folder: &Path, found: &[PageFile]) {
    pages::delete_unfinished(folder);
    let Ok(view) = open.view() else {
        return;
    };
    for file in found {
        if !conversation::shows_page(&view, file.thread.0, file.entry).unwrap_or(true) {
            let _ = pages::delete(folder, *file);
        }
    }
}

pub fn unused_ids() -> u64 {
    now() / 1000
}

impl Worker {
    pub fn open(
        start: Start,
        trouble: Arc<Trouble>,
        demand: Arc<Demand>,
        answer: &Sender<Saved>,
    ) -> Self {
        let Start { folder, access } = start;
        let mut worker = Self::new(folder, trouble, demand);
        if let Access::Off(note) = access {
            worker.trouble.set_off();
            worker.trouble.notice(note);
            let _ = answer.send(Saved::starting_at(unused_ids()));
            return worker;
        }
        worker.trouble.set_doing(Some(Doing::Opening));
        let place = Place::at(&worker.folder, list::read);
        if let Some(note) = place.note {
            worker.trouble.notice(note);
        }
        match place.opened {
            Some((open, listed)) => worker.begin(open, listed, place.is_whole, answer),
            None => {
                worker.trouble.set_off();
                let _ = answer.send(Saved::starting_at(unused_ids()));
                worker.trouble.set_doing(None);
            }
        }
        worker
    }

    fn begin(&mut self, open: Open, mut listed: Listed, is_whole: bool, answer: &Sender<Saved>) {
        for notice in listed.notices() {
            self.trouble.notice(notice);
        }
        let pictures = images::all_in(&self.folder);
        let shown = pages::all_in(&self.folder);
        let mut has_app = listed.has_app;
        if !has_app {
            let database = self.folder.join(conversation::FILE);
            if state_file::has_set_aside(&database) || !pictures.is_empty() || !shown.is_empty() {
                listed.saved.next = listed.saved.next.max(unused_ids());
            }
            let first = ListChange::first(&listed.saved);
            has_app = write::write(&open, &first).is_ok();
            if !has_app {
                self.queue.push(Work::List(first));
            }
        }
        if has_app {
            delete_old_files(&self.folder);
        }
        let _ = answer.send(listed.saved.clone());
        self.trouble.set_doing(None);
        if is_whole && listed.has_app && listed.is_readable() {
            sweep(&open, &self.folder, &pictures, &listed);
            sweep_pages(&open, &self.folder, &shown);
        }
        self.storage = Storage::Open(open);
        self.clean_up(listed);
    }
}
