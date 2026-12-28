use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use flume::{Receiver, RecvTimeoutError, Sender};

use super::conversation::{Offered, Save};
use super::demand::Demand;
use super::list::change::ListChange;
use super::now;
use super::record::Saved;
use super::trouble::{Doing, Trouble, Unsaved};
use super::worker::Worker;
use crate::thread::ThreadId;
use crate::thread::message::ImageFile;
use crate::thread::opening::offer::Offer;
use crate::thread::transcript::kept::Kept;

const THREAD: &str = "harness-database";
const STOPPED: &str =
    "Changes are not saved: the part of Harness that saves them has stopped. Start Harness again.";

pub const STOPPED_READING: &str = "Harness has stopped reading conversations.";

pub type Reading = Receiver<Result<Kept, String>>;

pub enum Access {
    Held,
    Off(String),
}

pub struct Wanted {
    pub harness: String,
    pub folder: String,
}

pub enum Ask {
    List(ListChange),
    Save(Save),
    Read {
        thread: ThreadId,
        wanted: Wanted,
        answer: Sender<Result<Kept, String>>,
    },
    KeepOffer(Offered),
    ReadOffer {
        wanted: Wanted,
        answer: Sender<Option<Offer>>,
    },
    Remove {
        thread: ThreadId,
        files: Vec<ImageFile>,
    },
    DiscardImages(Vec<ImageFile>),
    #[cfg(test)]
    Flush(Sender<()>),
    #[cfg(test)]
    Break,
    End(Sender<bool>),
}

pub struct Start {
    pub folder: PathBuf,
    pub access: Access,
}

#[derive(Clone)]
pub struct Conversations {
    asks: Sender<Ask>,
    demand: Arc<Demand>,
}

fn wanted(harness: &str, folder: &Path) -> Wanted {
    Wanted {
        harness: harness.to_string(),
        folder: folder.to_string_lossy().into_owned(),
    }
}

impl Conversations {
    fn ask(&self, ask: Ask) {
        self.demand.asked();
        let _ = self.asks.send(ask);
    }

    pub fn list(&self, change: ListChange) {
        self.ask(Ask::List(change));
    }

    pub fn save(&self, save: Save) {
        self.ask(Ask::Save(save));
    }

    pub fn read(&self, thread: ThreadId, harness: &str, folder: &Path) -> Reading {
        let (answer, reading) = flume::bounded(1);
        self.ask(Ask::Read {
            thread,
            wanted: wanted(harness, folder),
            answer,
        });
        reading
    }

    pub fn keep_offer(&self, harness: &str, folder: &Path, offer: Offer) {
        let Wanted { harness, folder } = wanted(harness, folder);
        self.ask(Ask::KeepOffer(Offered {
            harness,
            folder,
            at: now(),
            offer,
        }));
    }

    pub fn read_offer(&self, harness: &str, folder: &Path) -> Receiver<Option<Offer>> {
        let (answer, reading) = flume::bounded(1);
        let wanted = wanted(harness, folder);
        self.ask(Ask::ReadOffer { wanted, answer });
        reading
    }

    pub fn remove(&self, thread: ThreadId, files: Vec<ImageFile>) {
        self.ask(Ask::Remove { thread, files });
    }

    pub fn discard_images(&self, files: Vec<ImageFile>) {
        self.ask(Ask::DiscardImages(files));
    }

    #[cfg(test)]
    pub fn break_worker(&self) {
        self.ask(Ask::Break);
    }

    #[cfg(test)]
    pub fn flush(&self, wait: Duration) -> bool {
        let (done, is_done) = flume::bounded(1);
        self.ask(Ask::Flush(done));
        !matches!(is_done.recv_timeout(wait), Err(RecvTimeoutError::Timeout))
    }
}

pub struct Keeper {
    conversations: Conversations,
    trouble: Arc<Trouble>,
    troubles: Receiver<()>,
    worker: Option<JoinHandle<()>>,
}

impl Keeper {
    pub fn start(start: Start) -> (Self, Receiver<Saved>) {
        let (asks, inbox) = flume::unbounded();
        let (trouble, troubles) = Trouble::new();
        let (answer, listed) = flume::bounded(1);
        let demand = Arc::new(Demand::default());
        let told = trouble.clone();
        let heard = demand.clone();
        let started = std::thread::Builder::new()
            .name(THREAD.into())
            .spawn(move || {
                let trouble = told.clone();
                let run = move || Worker::open(start, trouble, heard, &answer).run(&inbox);
                if catch_unwind(AssertUnwindSafe(run)).is_err() {
                    told.set_doing(None);
                    told.set(Some(STOPPED.to_string()));
                }
            });
        if let Err(e) = &started {
            trouble.set(Some(format!("Changes are not saved: {e}.")));
        }
        let keeper = Self {
            conversations: Conversations { asks, demand },
            trouble,
            troubles,
            worker: started.ok(),
        };
        (keeper, listed)
    }

    pub fn conversations(&self) -> &Conversations {
        &self.conversations
    }

    pub fn trouble(&self) -> Option<String> {
        self.trouble.said()
    }

    pub fn is_saving(&self) -> bool {
        self.trouble.is_saving()
    }

    #[cfg(test)]
    pub fn stop_saving(&self) {
        self.trouble.set_off();
    }

    #[cfg(test)]
    pub fn set_doing(&self, doing: Option<Doing>) {
        self.trouble.set_doing(doing);
    }

    pub fn doing(&self) -> Option<(Doing, Duration)> {
        self.trouble.doing()
    }

    pub fn notices(&self) -> Vec<String> {
        self.trouble.notices()
    }

    pub fn unsaved(&self) -> Vec<Unsaved> {
        self.trouble.unsaved()
    }

    pub fn troubles(&self) -> Receiver<()> {
        self.troubles.clone()
    }

    pub fn end(&mut self, longest: Duration) -> bool {
        let Some(worker) = self.worker.take() else {
            return true;
        };
        self.conversations.demand.leave();
        let (answer, is_done) = flume::bounded(1);
        self.conversations.ask(Ask::End(answer));
        match is_done.recv_timeout(longest) {
            Ok(is_all_written) => {
                let _ = worker.join();
                is_all_written
            }
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => false,
        }
    }
}
