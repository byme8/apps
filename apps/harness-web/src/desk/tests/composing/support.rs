use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Value, json};

use crate::desk::tests::{LONGEST_WAIT, Room};
use crate::desk::timers::Purpose;
use crate::desk::{Note, WindowName};
use crate::link::compose::message_box::{BoxAct, MessageBox};
use crate::link::intent::{Decision, Intent};
use crate::server::command::Command;
use crate::server::event::{ConfigOption, Event, Opened};
use crate::store::record::Saved;
use crate::store::tests::support::{Scratch, png};
use crate::thread::ThreadId;
use crate::thread::message::{ImageFile, Message, Sender};

pub const FIRST: u64 = 1;

pub fn queued(messages: Vec<Message>) -> (Scratch, Saved) {
    let scratch = Scratch::new();
    let mut saved = crate::desk::tests::support::saved(&scratch, 2, Some(FIRST));
    saved.threads[0].unsent.queue = messages;
    (scratch, saved)
}

pub fn from_agent(text: &str) -> Message {
    let from = Sender {
        thread: ThreadId(2),
        title: "Thread 2".to_string(),
    };
    Message {
        from: Some(from),
        ..Message::plain(text)
    }
}

pub fn failed(has_session_ended: bool) -> Value {
    json!({ "event": "failed", "data": {
        "kind": "agent",
        "message": "The agent broke off.",
        "detail": "",
        "sessionEnded": has_session_ended,
    } })
}

pub fn prompts(told: &[Command]) -> Vec<String> {
    let texts = told.iter().filter_map(|command| match command {
        Command::Prompt { text, .. } => Some(text.clone()),
        _ => None,
    });
    texts.collect()
}

pub fn steers(told: &[Command]) -> Vec<String> {
    let texts = told.iter().filter_map(|command| match command {
        Command::Steer { text, .. } => Some(text.clone()),
        _ => None,
    });
    texts.collect()
}

pub fn folders(told: &[Command]) -> Vec<PathBuf> {
    let made = told.iter().filter_map(|command| match command {
        Command::Create { folder, .. } => Some(folder.clone()),
        _ => None,
    });
    made.collect()
}

pub fn offer(options: Value) -> Vec<ConfigOption> {
    serde_json::from_value(options).expect("options in the server's shape")
}

impl Room {
    pub fn says(&mut self, text: &str) {
        let thread = self.thread();
        self.does(Intent::Send(self.typed_in(thread, text)));
    }

    pub fn acts(&mut self, act: BoxAct) {
        let thread = self.thread();
        self.does(Intent::Compose { thread, act });
    }

    pub fn acts_quietly(&mut self, act: BoxAct) {
        let thread = self.thread();
        self.intend(Intent::Compose { thread, act });
        self.desk.settle();
    }

    pub fn message_box(&self) -> MessageBox {
        self.talk().message_box()
    }

    pub fn queued(&self) -> Vec<String> {
        let messages = self.message_box().queue.messages.into_iter();
        messages.map(|message| message.text).collect()
    }

    pub fn key(&self, at: usize) -> u64 {
        self.message_box().queue.messages[at].key
    }

    pub fn images(&self) -> Vec<String> {
        let images = self.message_box().images.into_iter();
        images.map(|image| image.name).collect()
    }

    pub fn image_file(&self, name: &str) -> PathBuf {
        self.scratch.file("data").join("images").join(name)
    }

    pub fn opens_reading(&mut self, options: Vec<ConfigOption>, read: Vec<String>) {
        let thread = ThreadId(self.thread());
        let opened = Opened {
            session: format!("session-{}", thread.0),
            options,
            mark: None,
            read,
        };
        self.desk.route(Event::Opening { thread });
        self.desk.route(Event::Opened { thread, opened });
        self.pump();
    }

    pub fn takes(&mut self, told: &[Command]) {
        for command in told {
            if let Command::Prompt {
                thread, message, ..
            }
            | Command::Steer {
                thread, message, ..
            } = command
            {
                let (thread, message) = (*thread, *message);
                self.desk.route(Event::Taken { thread, message });
            }
        }
        self.pump();
    }

    pub fn announces(&mut self, number: u32) {
        self.acts_quietly(BoxAct::Upload { number });
    }

    pub fn uploads(&mut self, number: u32, bytes: Vec<u8>) {
        self.uploads_for(self.thread(), number, bytes);
    }

    pub fn uploads_for(&mut self, thread: u64, number: u32, bytes: Vec<u8>) {
        let thread = ThreadId(thread);
        self.desk.take(Note::Bytes {
            window: WindowName::Main,
            thread,
            number,
            bytes,
        });
        self.desk.settle();
    }

    pub fn adds(&mut self) {
        loop {
            let note = self.notes.recv_timeout(LONGEST_WAIT).expect("a note");
            let is_it = matches!(note, Note::Added { .. });
            self.desk.take(note);
            self.desk.settle();
            if is_it {
                return;
            }
        }
    }

    pub fn has_picture(&mut self, number: u32) -> ImageFile {
        self.announces(number);
        self.uploads(number, png());
        self.adds();
        ImageFile(self.images().pop().expect("a picture"))
    }

    pub fn has_file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let folder = self.scratch.file("project");
        fs::create_dir_all(&folder).expect("a folder");
        let file = folder.join(name);
        fs::write(&file, bytes).expect("a file");
        file
    }

    pub fn starts_to_quit(&mut self) {
        self.intend(Intent::Quit);
        self.desk.settle();
        if self.dialog().is_some() {
            let (dialog, ..) = self.asked();
            let choice = Decision::Confirm;
            self.intend(Intent::Decide { dialog, choice });
            self.desk.settle();
        }
    }

    pub fn finishes(mut self) -> Self {
        self.desk.leave_when_stopped(&self.notes);
        if !self.desk.has_left() {
            self.desk.timers.set(Purpose::Finish, Duration::ZERO);
            self.desk.settle();
            self.desk.leave_when_stopped(&self.notes);
        }
        assert!(self.desk.has_left());
        self.restart()
    }

    pub fn quits(mut self) -> Self {
        self.starts_to_quit();
        self.finishes()
    }

    pub fn switches_to(&mut self, thread: u64) {
        self.intend(Intent::Open { thread });
        self.desk.settle();
    }

    pub fn sends_quietly(&mut self, text: &str) {
        let thread = self.thread();
        self.intend(Intent::Send(self.typed_in(thread, text)));
        self.desk.settle();
    }
}
