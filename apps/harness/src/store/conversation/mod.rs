mod content;
mod convert;
pub mod entities;
mod header;
mod load;
mod offers;
mod older;
mod opening;
mod save;
pub mod scripts;
mod sessions;
pub mod sub_agents;
pub mod topics;
mod unsaved;
mod worker_run;
pub mod writes;

use std::cell::Cell;
use std::path::{Path, PathBuf};

use rust_database::{Builder, Database, Entity, Peer, Query, Result, Row, Snapshot};

use super::list::entities::{StoredApp, StoredGroup, StoredThread};
use crate::store::pins::StoredPin;
use crate::takeover;
use crate::thread::ThreadId;
use crate::thread::message::ImageFile;
use crate::thread::pins::Pin;
use crate::thread::session::SessionState;
use crate::thread::sub_agents::KeptRun;
use crate::thread::topics::TopicsChange;
use crate::thread::transcript::saving::{Changed, Collected};
use crate::thread::unsent::Unsent;
use entities::{Piece, SentPicture, StoredEntry, StoredSession};
use offers::StoredOffer;
use sub_agents::{RunPiece, StoredRun};
use topics::{StoredPart, StoredTopic};
use writes::Tally;

pub use content::StoredSender;
#[cfg(test)]
pub use content::{
    Body, StoredDelivery, StoredProgress, StoredSpeaker, StoredStep, StoredToolBody, StoredToolKind,
};
pub use load::{joined, read, replay};
pub use offers::{NO_FOLDER, Offered, keep_offer, newest_offer, read_offer};
#[cfg(test)]
pub use older::content_v2::StoredContent as StoredContentOfVersion2;
#[cfg(test)]
pub use older::content_v3::StoredContent as StoredContentOfVersion3;
pub use opening::{Place, is_of_older_layout, reopen};
pub use save::{LONGEST_TITLE, clipped, cut, write};
pub use unsaved::{is_hopeless, write_each};

pub const FILE: &str = "harness.db";
const CACHE: usize = 16 * 1024 * 1024;

pub struct Save {
    pub thread: ThreadId,
    pub harness: String,
    pub folder: PathBuf,
    pub collected: Collected,
    pub sessions: Vec<(String, SessionState)>,
    pub topics: TopicsChange,
    pub pins: Option<Vec<Pin>>,
    pub sub_agents: Vec<KeptRun>,
    pub unsent: Option<Unsent>,
}

impl Save {
    pub fn files(&self) -> impl Iterator<Item = &ImageFile> {
        let entries = self.collected.entries.iter();
        let sent = entries.filter_map(|change| match &change.content {
            Changed::User(message) => Some(&message.files),
            Changed::Tool(tool) => Some(&tool.images),
            Changed::Grown(_) | Changed::Plan(_) | Changed::Page(_) => None,
        });
        let unsent = self.unsent.iter().flat_map(Unsent::all_images);
        sent.flatten().chain(unsent)
    }
}

pub struct Open {
    pub db: Database,
    pub tally: Cell<Tally>,
    peer: Peer,
}

pub trait Collections: Sized {
    fn with<T: Entity>(self) -> Self;
}

impl Collections for Builder {
    fn with<T: Entity>(self) -> Self {
        self.collection::<T>()
    }
}

pub fn every_collection<C: Collections>(to: C) -> C {
    to.with::<StoredApp>()
        .with::<StoredGroup>()
        .with::<StoredThread>()
        .with::<StoredEntry>()
        .with::<Piece>()
        .with::<SentPicture>()
        .with::<StoredSession>()
        .with::<StoredOffer>()
        .with::<StoredTopic>()
        .with::<StoredPart>()
        .with::<StoredPin>()
        .with::<StoredRun>()
        .with::<RunPiece>()
}

impl Open {
    fn builder() -> Builder {
        every_collection(Database::builder().cache_bytes(CACHE))
    }

    pub fn at(folder: &Path) -> Result<Self> {
        let db = Self::builder()
            .open_or_migrate(folder.join(FILE), |_| takeover::reached("migrating"))?;
        let peer = db.peer(CACHE)?;
        Ok(Self {
            db,
            tally: Cell::default(),
            peer,
        })
    }

    pub fn view(&self) -> Result<Snapshot> {
        self.peer.sync()?;
        Ok(self.peer.snapshot())
    }
}

pub fn shows_picture(view: &Snapshot, file: &str) -> Result<bool> {
    Ok(first(view, &Query::<SentPicture>::equal("file", file))?.is_some())
}

pub fn shows_page(view: &Snapshot, thread: u64, entry: u64) -> Result<bool> {
    let found = first(view, &entry_at(thread, entry))?;
    Ok(found.is_some_and(|row| matches!(row.value.content, content::StoredContent::Page { .. })))
}

pub fn first<T: Entity>(view: &Snapshot, query: &Query<T>) -> Result<Option<Row<T>>> {
    Ok(query.page(view, None, 1)?.rows.pop())
}

pub fn all<T: Entity>(view: &Snapshot, query: Query<T>) -> Result<Vec<Row<T>>> {
    let query = query.scan_budget(usize::MAX);
    Ok(query.page(view, None, usize::MAX)?.rows)
}

fn entry_at(thread: u64, position: u64) -> Query<StoredEntry> {
    Query::range::<u64>("by_position", thread, position..=position)
}

pub fn pieces_of(thread: u64, position: u64) -> Query<Piece> {
    Query::range::<u64>("by_entry", thread, position..=position)
}

fn pictures_of(thread: u64, position: u64) -> Query<SentPicture> {
    Query::range::<u64>("by_entry", thread, position..=position)
}

pub fn session_of(thread: u64, harness: &str) -> Query<StoredSession> {
    Query::equal("of_harness", (thread, harness))
}
