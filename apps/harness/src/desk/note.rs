use std::path::PathBuf;
use std::sync::Arc;

use flume::Sender;

use super::agents::{Caller, Looked};
use super::large::seen::Seen;
use super::remote;
use super::side_panel::Heard;
use super::talk::drawing::Compared;
pub use super::talk::images::intake::Added;
use super::terminals::Watch;
use super::{QuitBy, WindowName};
use crate::files::list::Listing;
use crate::instance::Asked;
use crate::link::compose::message_box::FoundFiles;
use crate::link::intent::Intent;
use crate::link::outlet::Send;
use crate::pages::pack::Packed;
use crate::repository::Repository;
use crate::server::event::Event;
use crate::server::runtime::Survey;
use crate::store::record::Saved;
use crate::terminal::{self, SendBytes};
use crate::thread::ThreadId;
use crate::thread::opening::offer::Offer;
use crate::thread::transcript::kept::Kept;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Moved {
    Over {
        files: Option<Vec<PathBuf>>,
        x: i32,
        y: i32,
    },
    Dropped {
        files: Vec<PathBuf>,
        x: i32,
        y: i32,
    },
    Left,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddedFrom {
    Upload(u32),
    Files,
}

pub enum Note {
    Intent {
        window: WindowName,
        intent: Intent,
    },
    Subscribe {
        window: WindowName,
        send: Send,
    },
    Active {
        window: WindowName,
        is_active: bool,
    },
    Crashed {
        window: WindowName,
        times: u32,
    },
    FolderChosen {
        window: WindowName,
        folder: Option<PathBuf>,
    },
    Started(Asked),
    Quit {
        by: QuitBy,
    },
    QuitAnswered {
        asked: u32,
        may_quit: bool,
    },
    Server {
        run: u64,
        event: Event,
    },
    Surveyed(Survey),
    Listed(Saved),
    Kept {
        thread: ThreadId,
        kept: Box<Result<Kept, String>>,
    },
    Offer {
        thread: ThreadId,
        harness: String,
        offer: Offer,
    },
    LastWords {
        thread: ThreadId,
        words: Result<String, String>,
    },
    ToSort {
        thread: ThreadId,
        number: u64,
        entries: Result<Vec<String>, String>,
    },
    Packed {
        thread: ThreadId,
        key: u64,
        packed: Result<Packed, String>,
    },
    Compared {
        thread: ThreadId,
        sub_agent: Option<String>,
        compared: Compared,
    },
    Bytes {
        window: WindowName,
        thread: ThreadId,
        number: u32,
        bytes: Vec<u8>,
    },
    Added {
        thread: ThreadId,
        source: AddedFrom,
        added: Vec<Added>,
    },
    Copied {
        thread: ThreadId,
        files: Vec<PathBuf>,
    },
    Dragged {
        window: WindowName,
        moved: Moved,
    },
    FilesRead {
        thread: ThreadId,
        folder: PathBuf,
        listing: Arc<Listing>,
    },
    Found {
        thread: ThreadId,
        found: FoundFiles,
    },
    Large {
        window: WindowName,
        number: u32,
        seen: Seen,
    },
    SidePanel(Heard),
    Looked {
        caller: Caller,
        what: Box<Looked>,
    },
    SearchOn {
        thread: ThreadId,
        lookup: u64,
    },
    Repository {
        folder: PathBuf,
        repository: Option<Repository>,
    },
    WatchTerminal {
        window: WindowName,
        watch: Watch,
        send: SendBytes,
    },
    Terminal {
        thread: ThreadId,
        run: u32,
        told: terminal::Told,
    },
    Closed {
        window: WindowName,
    },
    Remote(remote::Heard),
    Troubled,
    Leave(Sender<()>),
}
