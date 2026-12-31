mod clearing;
mod erasing;
mod queue;
mod reading;
mod retry;
mod scripts;
pub mod start;
mod writing;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use flume::{Receiver, RecvTimeoutError, Sender};

use self::erasing::Erasing;
use self::queue::{Queue, Work};
use self::retry::Retry;
use self::scripts::OldScripts;
use super::conversation::Open;
use super::database::Ask;
use super::demand::Demand;
use super::images;
use super::trouble::Trouble;
use super::upkeep::Upkeep;
use crate::thread::ThreadId;
use crate::thread::message::ImageFile;

enum Storage {
    Off,
    Shut(String),
    Open(Open),
}

pub struct Worker {
    folder: PathBuf,
    trouble: Arc<Trouble>,
    demand: Arc<Demand>,
    storage: Storage,
    queue: Queue,
    stored: HashSet<ThreadId>,
    forgotten: HashSet<ThreadId>,
    erasing: Erasing,
    upkeep: Upkeep,
    old_scripts: OldScripts,
    unstored_files: HashMap<ThreadId, Vec<ImageFile>>,
    retry: Retry,
    #[cfg(test)]
    flushes: Vec<Sender<()>>,
}

impl Worker {
    fn new(folder: PathBuf, trouble: Arc<Trouble>, demand: Arc<Demand>) -> Self {
        Self {
            folder,
            trouble,
            demand,
            storage: Storage::Off,
            queue: Queue::default(),
            stored: HashSet::new(),
            forgotten: HashSet::new(),
            erasing: Erasing::default(),
            upkeep: Upkeep::default(),
            old_scripts: OldScripts::default(),
            unstored_files: HashMap::new(),
            retry: Retry::default(),
            #[cfg(test)]
            flushes: Vec::new(),
        }
    }

    fn is_off(&self) -> bool {
        matches!(self.storage, Storage::Off)
    }

    pub fn run(mut self, asks: &Receiver<Ask>) {
        loop {
            let first = match self.pause() {
                Some(pause) => asks.recv_timeout(pause),
                None => asks.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            let mut next = match first {
                Ok(ask) => Some(ask),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break,
            };
            while let Some(ask) = next {
                self.demand.taken();
                if let Ask::End(answer) = ask {
                    self.end(&answer);
                    return;
                }
                self.serve(ask);
                next = asks.try_recv().ok();
            }
            self.work();
        }
        self.finish();
    }

    fn pause(&self) -> Option<Duration> {
        if self.is_off() {
            return None;
        }
        if let Some(left) = self.retry.left() {
            return Some(left);
        }
        let has_work = !self.queue.is_empty() || matches!(self.storage, Storage::Shut(_));
        if has_work {
            Some(Duration::ZERO)
        } else {
            let scripts = Some(self.old_scripts.pause());
            let pauses = [self.erasing.pause(), self.upkeep_pause(), scripts];
            pauses.into_iter().flatten().min()
        }
    }

    fn end(mut self, answer: &Sender<bool>) {
        let is_all_written = self.finish();
        drop(self);
        let _ = answer.send(is_all_written);
    }

    fn finish(&mut self) -> bool {
        while !self.is_off() && !self.queue.is_empty() {
            if let Err(e) = self.write_first() {
                self.fail(&e);
                return false;
            }
        }
        true
    }

    fn work(&mut self) {
        if !self.is_off() && !self.retry.is_waiting() {
            match self.step() {
                Ok(()) => {
                    self.retry.worked();
                    self.trouble.set(None);
                }
                Err(e) => self.fail(&e),
            }
        }
        #[cfg(test)]
        if self.is_off() || self.queue.is_empty() && self.erasing.is_empty() {
            for done in self.flushes.drain(..) {
                let _ = done.send(());
            }
        }
    }

    fn fail(&mut self, e: &str) {
        let e = e.trim_end_matches('.');
        self.storage = Storage::Shut(e.to_string());
        self.retry.failed();
        self.trouble.set(Some(format!(
            "Changes are not saved: {e}. Harness tries again."
        )));
    }

    fn step(&mut self) -> Result<(), String> {
        self.open_again()?;
        let has_waited = !self.queue.is_empty();
        if has_waited {
            self.write_first()?;
        }
        let tidied = if self.demand.is_leaving() {
            Ok(())
        } else if !has_waited {
            self.tidy_some()
        } else if self.upkeep.must_forget() {
            self.forget_some()
        } else {
            Ok(())
        };
        tidied.map_err(|e| e.to_string())
    }

    fn serve(&mut self, ask: Ask) {
        match ask {
            Ask::List(change) => self.take(Work::List(change)),
            Ask::Save(save) if self.forgotten.contains(&save.thread) => {}
            Ask::Save(save) if self.is_off() => {
                let files = self.unstored_files.entry(save.thread).or_default();
                files.extend(save.files().cloned());
            }
            Ask::Save(save) => self.take(Work::Save(save)),
            Ask::KeepOffer(offered) => self.queue.push(Work::Offer(offered)),
            Ask::DiscardImages(files) => self.take(Work::Discard(files)),
            Ask::Remove { thread, files } => self.remove(thread, files),
            Ask::Read {
                thread,
                wanted,
                answer,
            } => {
                let _ = answer.send(self.read(thread, &wanted));
            }
            Ask::ReadOffer { wanted, answer } => {
                let _ = answer.send(self.read_offer(&wanted));
            }
            #[cfg(test)]
            Ask::Flush(done) => self.flushes.push(done),
            #[cfg(test)]
            Ask::Break => panic!("a test stops the worker"),
            Ask::End(_) => {}
        }
    }

    fn take(&mut self, work: Work) {
        if !self.is_off() {
            self.queue.push(work);
        }
    }

    fn remove(&mut self, thread: ThreadId, mut files: Vec<ImageFile>) {
        self.forgotten.insert(thread);
        files.extend(self.queue.take_out(thread));
        files.extend(self.unstored_files.remove(&thread).unwrap_or_default());
        if self.is_off() {
            self.delete(&files);
        } else {
            self.queue.push(Work::Remove { thread, files });
        }
    }

    fn delete(&self, files: &[ImageFile]) {
        for file in files {
            let _ = images::delete(&self.folder, file);
        }
    }
}
