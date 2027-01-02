pub mod boards;
pub mod conversation;
pub mod database;
mod demand;
mod folders;
pub mod groups;
pub mod images;
mod list;
pub mod pages;
pub mod pins;
pub mod record;
mod removal;
pub mod sharing;
pub mod standing;
#[cfg(test)]
pub mod tests;
pub mod threads;
pub mod tree;
mod trouble;
mod upkeep;
mod worker;

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use flume::Receiver;

use self::database::{Access, Conversations, Keeper, Start};
use self::list::change::{Handed, ListChange};
use self::record::Saved;
pub use self::trouble::Doing;
use self::trouble::Unsaved;
use self::worker::start::unused_ids;
use crate::instance::{self, Asked, Held, Hold};
use crate::thread::ThreadId;
use crate::thread::message::ImageFile;

const UNTITLED: &str = "a thread without a title";
pub const LAST_SAVES: Duration = Duration::from_secs(30);

pub struct Store {
    folder: PathBuf,
    saved: Saved,
    handed: Handed,
    version: u64,
    is_listed: bool,
    listed: Receiver<Saved>,
    keeper: Keeper,
    held: Option<Held>,
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

pub fn list_without_store() -> Saved {
    Saved::starting_at(unused_ids())
}

#[cfg(test)]
pub fn list_in(folder: &Path) -> Saved {
    let open = conversation::Open::at(folder).expect("a database that opens");
    let view = open.view().expect("a view of the database");
    list::read(&view).expect("a list that can be read").saved
}

impl Store {
    pub fn open(folder: PathBuf, hold: Option<Hold>) -> Self {
        let hold = hold.unwrap_or_else(|| instance::hold(&folder));
        let (access, held) = match hold {
            Ok(held) => (Access::Held, Some(held)),
            Err(note) => (Access::Off(note), None),
        };
        let (keeper, listed) = Keeper::start(Start {
            folder: folder.clone(),
            access,
        });
        Self {
            folder,
            saved: Saved::default(),
            handed: Handed::default(),
            version: 0,
            is_listed: false,
            listed,
            keeper,
            held,
        }
    }

    #[cfg(test)]
    pub fn wait_for_list(&mut self, longest: Duration) -> bool {
        match self.listed.recv_timeout(longest) {
            Ok(saved) => self.take(saved),
            Err(flume::RecvTimeoutError::Disconnected) => self.take(list_without_store()),
            Err(flume::RecvTimeoutError::Timeout) => {}
        }
        self.is_listed
    }

    pub fn listed(&self) -> Receiver<Saved> {
        self.listed.clone()
    }

    pub fn take(&mut self, saved: Saved) {
        self.handed = Handed::of(&saved);
        self.saved = saved;
        self.is_listed = true;
        self.version += 1;
        if self.saved.end_what_worked(now()) {
            self.send_all();
        }
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    pub fn is_listed(&self) -> bool {
        self.is_listed
    }

    pub fn conversations(&self) -> &Conversations {
        self.keeper.conversations()
    }

    pub fn troubles(&self) -> Receiver<()> {
        self.keeper.troubles()
    }

    pub fn requests(&mut self) -> Option<Receiver<Asked>> {
        self.held.as_mut()?.requests()
    }

    pub fn stop_listening(&mut self) {
        if let Some(held) = &mut self.held {
            held.stop_listening();
        }
    }

    pub fn saved(&self) -> &Saved {
        &self.saved
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn failure(&self) -> Option<String> {
        self.keeper.trouble()
    }

    pub fn is_saving(&self) -> bool {
        self.keeper.is_saving()
    }

    #[cfg(test)]
    pub fn stop_saving(&self) {
        self.keeper.stop_saving();
    }

    #[cfg(test)]
    pub fn set_doing(&self, doing: Option<Doing>) {
        self.keeper.set_doing(doing);
    }

    pub fn doing(&self) -> Option<(Doing, Duration)> {
        self.keeper.doing()
    }

    pub fn notices(&self) -> Vec<String> {
        let mut notices = self.keeper.notices();
        let unsaved = self.keeper.unsaved();
        notices.extend(unsaved.iter().map(|unsaved| self.named(unsaved)));
        notices
    }

    fn named(&self, unsaved: &Unsaved) -> String {
        let Unsaved { thread, what, why } = unsaved;
        let title = self
            .thread(*thread)
            .and_then(|record| record.title.as_ref());
        let title = title.map_or(UNTITLED.to_string(), |title| {
            format!("\u{201C}{title}\u{201D}")
        });
        format!("{what} in {title} was not saved: {why}.")
    }

    fn send(&self, change: Option<ListChange>) {
        if let Some(change) = change {
            self.conversations().list(change);
        }
    }

    fn send_all(&mut self) {
        self.version += 1;
        if self.is_listed {
            let change = self.handed.all(&self.saved);
            self.send(change);
        }
    }

    fn send_one(&mut self, thread: ThreadId) {
        self.version += 1;
        if self.is_listed {
            let change = self.handed.one(&self.saved, thread);
            self.send(change);
        }
    }

    pub fn change<R>(&mut self, change: impl FnOnce(&mut Saved) -> R) -> R {
        let result = change(&mut self.saved);
        self.send_all();
        result
    }

    pub fn discard_images(&self, gone: &[ImageFile]) {
        if !gone.is_empty() {
            self.conversations().discard_images(gone.to_vec());
        }
    }

    pub fn end(&mut self) -> bool {
        let longest = if self.is_listed {
            LAST_SAVES
        } else {
            Duration::ZERO
        };
        self.keeper.end(longest)
    }

    #[cfg(test)]
    pub fn put(&mut self, saved: Saved) {
        self.saved = saved;
        self.send_all();
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        self.end();
    }
}
