mod answering;
mod drawing;
mod standing;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use flume::Receiver;
use serde_json::{Value, json};

use super::{Opener, Talk, TalkStart};
use crate::desk::Note;
use crate::harness::names::Names;
use crate::link::change::Row;
use crate::pages::pictures::Pictures;
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::server::event::{Event, Opened};
use crate::store::Store;
use crate::store::tests::support::{Scratch, open};
use crate::thread::state::State;

const LONGEST_WAIT: Duration = Duration::from_secs(20);

struct Room {
    talk: Talk,
    notes: Receiver<Note>,
    commands: Receiver<Command>,
    _store: Store,
    _scratch: Scratch,
}

impl Room {
    fn new() -> Self {
        let scratch = Scratch::new();
        let mut store = open(&scratch);
        let folder = PathBuf::from("/work");
        let id = store.new_thread("fake", &folder);
        let (inbox, notes) = flume::unbounded();
        let mut talk = Talk::open(TalkStart {
            record: store.thread(id).expect("the new thread"),
            group: None,
            conversations: store.conversations().clone(),
            names: Arc::default(),
            opener: Opener::User,
            pictures: Pictures::in_data("", Path::new("")),
            inbox,
        });
        let (connection, commands) = Connection::by_hand();
        talk.set_connection(Some(connection));
        let mut room = Self {
            talk,
            notes,
            commands,
            _store: store,
            _scratch: scratch,
        };
        let kept = room.next(|note| match note {
            Note::Kept { kept, .. } => Some(kept),
            _ => None,
        });
        room.talk.show_copy(*kept);
        room
    }

    fn opened() -> Self {
        let mut room = Self::new();
        room.talk.thread.address("Fake agent");
        assert!(room.talk.thread.opening());
        let opened = Opened {
            session: "session-1".to_string(),
            options: Vec::new(),
            mark: None,
            read: Vec::new(),
        };
        let thread = room.talk.id();
        room.talk.apply(Event::Opened { thread, opened });
        room
    }

    fn working() -> Self {
        let mut room = Self::opened();
        room.talk.send(1, "go".to_string());
        assert_eq!(*room.talk.thread.state(), State::Working);
        room.commands.drain();
        room
    }

    fn next<T>(&self, wanted: impl Fn(Note) -> Option<T>) -> T {
        loop {
            let note = self.notes.recv_timeout(LONGEST_WAIT);
            if let Some(found) = wanted(note.expect("a note")) {
                return found;
            }
        }
    }

    fn hears(&mut self, event: &str, data: Value) {
        let update = json!({ "event": event, "data": data });
        let update = serde_json::from_value(update).expect("an update in the server's shape");
        let thread = self.talk.id();
        self.talk.apply(Event::Update { thread, update });
    }

    fn uses(&mut self, tool: Value) -> u64 {
        let id = tool["id"].as_str().map(str::to_string);
        self.hears("tool", tool);
        self.key(&id.expect("an id"))
    }

    fn key(&self, tool: &str) -> u64 {
        let transcript = self.talk.thread.transcript();
        let at = transcript.tool_at(tool).expect("the tool");
        transcript.entries()[at].key
    }

    fn row(&self, key: u64) -> Row {
        let entries = self.talk.thread.transcript().entries();
        let entry = entries.iter().find(|entry| entry.key == key);
        self.talk.row_in(None, entry.expect("the entry"), || None)
    }

    fn knows(&mut self, thread: u64) {
        let threads = [(crate::thread::ThreadId(thread), "Other".to_string())];
        self.talk
            .know(Arc::new(Names::new(&[], threads.into_iter())));
    }

    fn compares(&mut self) {
        let compared = self.next(|note| match note {
            Note::Compared { compared, .. } => Some(compared),
            _ => None,
        });
        self.talk.compared_in(None, compared);
        self.talk.draw();
    }
}
