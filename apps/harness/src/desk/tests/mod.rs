mod agents;
mod around;
mod asking;
mod board;
mod calling;
mod composing;
mod console;
mod ending;
mod fixture;
mod further;
mod hand;
mod large;
mod limits;
mod notes;
mod pages;
mod settings;
mod showing;
mod stored;
mod support;
mod terminals;
mod threads;
mod together;

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use flume::{Receiver, Sender};

use super::talk::Talk;
use super::{Desk, Host, Note, Question, QuitBy, Then, WindowName};
use crate::args::{Args, RemoteArgs, ServerArgs};
use crate::link::change::Appearance;
use crate::link::intent::Intent;
use crate::pages::Served;
use crate::pages::pictures::Pictures;
use crate::pages::serve::Shelf;
use crate::repository::GitApp;
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::store::record::Saved;
use crate::store::tests::support::Scratch;
use crate::thread::ThreadId;

const LONGEST_WAIT: Duration = Duration::from_secs(20);
const MAIN: WindowName = WindowName::Main;

type Answers = Arc<Mutex<Option<Then<bool>>>>;

struct Recorder {
    told: Sender<String>,
    answers: Answers,
    folder: Option<PathBuf>,
}

impl Recorder {
    fn tell(&self, what: impl Into<String>) {
        let _ = self.told.send(what.into());
    }
}

impl Host for Recorder {
    fn wear(&self, _: Appearance) {}

    fn come_forward(&self, _: WindowName) {
        self.tell("come_forward");
    }

    fn copy(&self, text: String) {
        self.tell(format!("copy {text}"));
    }

    fn paste(&self, _: WindowName) {
        self.tell("paste");
    }

    fn choose_folder(&self, _: WindowName, then: Then<Option<PathBuf>>) {
        self.tell("choose_folder");
        then(self.folder.clone());
    }

    fn copied_files(&self, then: Then<Vec<PathBuf>>) {
        self.tell("copied_files");
        then(Vec::new());
    }

    fn open_outside(&self, url: String) {
        self.tell(format!("open_outside {url}"));
    }

    fn open_folder(&self, folder: PathBuf) {
        self.tell(format!("open_folder {}", folder.display()));
    }

    fn open_changes(&self, _: GitApp) {
        self.tell("open_changes");
    }

    fn open(&self, window: WindowName) {
        self.tell(format!("open {}", window.label()));
    }

    fn close(&self, window: WindowName) {
        self.tell(format!("close {}", window.label()));
    }

    fn ask(&self, question: Question, then: Then<bool>) {
        self.tell(format!("ask {} {}", question.title, question.text));
        *self.answers.lock().expect("no panic before") = Some(then);
    }

    fn stop_asking(&self) {
        self.tell("stop_asking");
    }

    fn refuse_quit(&self) {
        self.tell("refuse_quit");
    }

    fn quit(&self, by: QuitBy) {
        self.tell(format!("quit by {by:?}"));
    }
}

struct Room {
    desk: Desk,
    notes: Receiver<Note>,
    commands: Receiver<Command>,
    told: Receiver<String>,
    answers: Answers,
    scratch: Scratch,
}

impl Room {
    fn new() -> Self {
        let scratch = Scratch::new();
        let folder = scratch.path().to_path_buf();
        Self::in_data(scratch, Some(folder))
    }

    fn with(threads: u64, open: Option<u64>) -> Self {
        let scratch = Scratch::new();
        let saved = support::saved(&scratch, threads, open);
        Self::keeping(scratch, saved)
    }

    fn keeping(scratch: Scratch, saved: Saved) -> Self {
        stored::put(&scratch.file("data"), saved);
        let mut room = Self::in_data(scratch, None);
        room.serves();
        room
    }

    fn in_data(scratch: Scratch, folder: Option<PathBuf>) -> Self {
        let mut room = Self::before_the_list(scratch, folder);
        room.reads_the_list();
        room
    }

    fn reads_the_list(&mut self) {
        let saved = self.desk.store.listed().recv_timeout(LONGEST_WAIT);
        self.desk.listed(saved.expect("the list"));
    }

    fn before_the_list(scratch: Scratch, folder: Option<PathBuf>) -> Self {
        let args = Args {
            folder,
            thread: None,
            in_browser: false,
            data: scratch.file("data"),
            server: ServerArgs::new(),
            has_console: false,
            hold: None,
            remote: RemoteArgs::default(),
            live: None,
        };
        fs::create_dir_all(&args.data).expect("the data folder");
        let (inbox, notes) = flume::unbounded();
        let (tells, told) = flume::unbounded();
        let answers = Answers::default();
        let host = Recorder {
            told: tells,
            answers: answers.clone(),
            folder: Some(scratch.file("chosen")),
        };
        let served = Served {
            shelf: Shelf::with_addresses("page/"),
            pictures: Pictures::in_data("picture/", &args.data),
        };
        let mut desk = Desk::new(args, served, Box::new(host), inbox);
        let (connection, commands) = Connection::by_hand();
        desk.connection = Some(connection);
        Self {
            desk,
            notes,
            commands,
            told,
            answers,
            scratch,
        }
    }

    fn restart(self) -> Self {
        let Self { desk, scratch, .. } = self;
        drop(desk);
        let mut room = Self::in_data(scratch, None);
        room.serves();
        room
    }

    fn open(&self) -> Option<u64> {
        self.desk.open_in(MAIN).map(|thread| thread.0)
    }

    fn thread(&self) -> u64 {
        self.open().expect("a thread")
    }

    fn talk_of(&self, thread: u64) -> &Talk {
        let talk = self.desk.talks.get(&ThreadId(thread));
        talk.expect("a talk that is open")
    }

    fn talk(&self) -> &Talk {
        self.talk_of(self.thread())
    }

    fn talk_mut(&mut self) -> &mut Talk {
        let thread = ThreadId(self.thread());
        self.desk.talk_mut(thread).expect("a thread")
    }

    fn intend(&mut self, intent: Intent) {
        self.desk.intend(MAIN, intent);
    }
}
