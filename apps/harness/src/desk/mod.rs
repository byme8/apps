mod agents;
mod appearance;
mod around;
mod asking;
mod background;
mod board;
mod composing;
mod connect;
mod console;
mod ending;
mod hearing;
mod host;
mod large;
mod limits;
mod listing;
mod look;
mod note;
mod offers;
mod pins;
mod remote;
mod settings;
mod showing;
mod side_panel;
mod starting;
mod symbols;
mod taking;
mod talk;
mod talks;
mod terminals;
#[cfg(test)]
mod tests;
mod timers;
mod together;
mod windows;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use flume::{Receiver, RecvTimeoutError, Sender};

use crate::args::{Args, ServerArgs};
use crate::harness::Harness;
use crate::harness::names::Names;
use crate::instance::Asked;
use crate::pages::Served;
use crate::pages::pictures::Pictures;
use crate::pages::serve::Shelf;
use crate::server::ServerState;
use crate::server::connection::Connection;
use crate::server::runtime::Survey;
use crate::store::Store;
use crate::symbols::Index;
use crate::thread::ThreadId;
use appearance::Follower;
use around::Around;
use asking::notes::Said;
use background::Background;
use board::forking::Forks;
use board::going::Going;
use board::reports::Reports;
use board::sorting::Sorting;
use console::ByHand;
use ending::leaving::Leaving;
use ending::quitting::Quitting;
pub use host::{Host, Question, QuitBy, Then, WindowName};
use limits::Checks;
use listing::Listing;
pub use note::{Moved, Note};
use remote::Remote;
use settings::Checking;
use showing::Showing;
use side_panel::SidePanels;
use starting::Start;
use talk::Talk;
use terminals::Terminals;
pub use terminals::Watch;
use timers::{Purpose, Timers};
pub use windows::THIRD_CRASH;
use windows::Window;

const BETWEEN_SHOWS: Duration = Duration::from_millis(16);
const FOREVER: Duration = Duration::from_secs(3600);
const LOOK_AGAIN: Duration = Duration::from_millis(20);

pub struct Desk {
    inbox: Sender<Note>,
    store: Store,
    shelf: Shelf,
    pictures: Pictures,
    host: Box<dyn Host>,
    server: ServerState,
    server_args: ServerArgs,
    connection: Option<Connection>,
    run: u64,
    survey: Survey,
    harnesses: Vec<Harness>,
    names: Arc<Names>,
    talks: BTreeMap<ThreadId, Talk>,
    touched: BTreeSet<ThreadId>,
    windows: Vec<Window>,
    counted: u32,
    listing: Listing,
    going: Going,
    reports: Reports,
    sorting: Sorting,
    forks: Forks,
    said: Said,
    showing: Showing,
    asked: Vec<Asked>,
    follower: Follower,
    timers: Timers,
    shown_at: Instant,
    idle_after: Duration,
    quitting: Option<Quitting>,
    leaving: Option<Leaving>,
    start: Start,
    around: Around,
    background: Background,
    side_panels: SidePanels,
    symbols: Index,
    terminals: Terminals,
    settings: Checking,
    checks: Checks,
    console: ByHand,
    remote: Remote,
}

pub fn aside(name: &str, work: impl FnOnce() + std::marker::Send + 'static) {
    let named = std::thread::Builder::new().name(name.into());
    named.spawn(work).expect("start a helper thread");
}

pub fn open(args: Args, served: Served, host: Box<dyn Host>) -> Sender<Note> {
    let (inbox, notes) = flume::unbounded();
    let own = inbox.clone();
    let has_console = args.has_console;
    aside("desk", move || {
        let mut desk = Desk::new(args, served, host, own);
        desk.begin();
        if has_console {
            desk.open_further(WindowName::Console);
        }
        desk.work(&notes);
    });
    inbox
}

pub fn leave(desk: &Sender<Note>, longest: Duration) {
    let (left, waiting) = flume::bounded(1);
    let end = Instant::now() + longest;
    if desk.send(Note::Leave(left)).is_err() {
        return;
    }
    while !desk.is_disconnected() && Instant::now() < end {
        if waiting.recv_timeout(LOOK_AGAIN) != Err(RecvTimeoutError::Timeout) {
            return;
        }
    }
}

impl Desk {
    fn new(args: Args, served: Served, host: Box<dyn Host>, inbox: Sender<Note>) -> Self {
        let Served { shelf, pictures } = served;
        Self {
            inbox,
            store: Store::open(args.data, args.hold),
            shelf,
            pictures,
            host,
            server: ServerState::Starting,
            server_args: args.server,
            connection: None,
            run: 0,
            survey: Survey::default(),
            harnesses: Vec::new(),
            names: Arc::default(),
            talks: BTreeMap::new(),
            touched: BTreeSet::new(),
            windows: vec![Window::new(WindowName::Main)],
            counted: 0,
            listing: Listing::default(),
            going: Going::default(),
            reports: Reports::default(),
            sorting: Sorting::default(),
            forks: Forks::default(),
            said: Said::default(),
            showing: Showing::default(),
            asked: Vec::new(),
            follower: Follower::default(),
            timers: Timers::default(),
            shown_at: Instant::now(),
            idle_after: talks::idle::limit(),
            quitting: None,
            leaving: None,
            start: Start::new(args.folder, args.thread),
            around: Around::default(),
            background: Background::default(),
            side_panels: SidePanels::default(),
            symbols: Index::default(),
            terminals: Terminals::default(),
            settings: Checking::default(),
            checks: Checks::default(),
            console: ByHand::new(args.has_console),
            remote: Remote::new(args.remote),
        }
    }

    fn begin(&mut self) {
        self.follower = Follower::of_every_app();
        self.follow_appearance();
        self.follow_store();
        self.connect();
    }

    fn work(&mut self, notes: &Receiver<Note>) {
        while !self.has_left() {
            let next = self.timers.next();
            let next = next.unwrap_or_else(|| Instant::now() + FOREVER);
            match notes.recv_deadline(next) {
                Ok(note) => self.take(note),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            self.settle();
            self.leave_when_stopped(notes);
        }
    }

    fn settle(&mut self) {
        let due = self.timers.due();
        let shows = due.contains(&Purpose::Show) || due.contains(&Purpose::Bodies);
        for purpose in due {
            self.on_time(purpose);
        }
        self.hear_touched();
        self.mind_forks();
        self.hear_touched();
        self.mind_kept();
        self.sort();
        self.mind_told();
        if shows || self.shown_at.elapsed() >= BETWEEN_SHOWS {
            self.show();
        } else {
            self.timers.set_once(
                Purpose::Show,
                BETWEEN_SHOWS.saturating_sub(self.shown_at.elapsed()),
            );
        }
    }
}
