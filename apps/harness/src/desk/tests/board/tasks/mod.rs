mod forking;
mod giving;
mod refusing;
mod reporting;
mod telling;

mod unblocking;
mod waiting;

use std::fs;

use serde_json::{Value, json};

use super::{BoardAct, said_anew};
use crate::desk::tests::hand::{App, launch};
use crate::desk::tests::support::ended;
use crate::link::intent::Intent;
use crate::server::command::Command;
use crate::store::record::{Record, Saved};
use crate::thread::ThreadId;

const AGENTS: [(&str, bool); 3] = [("fake", true), ("able", true), ("plain", false)];

struct Sent {
    text: String,
    context: String,
}

struct Led {
    app: App,
    main: u64,
}

fn led(threads: u64, change: impl FnOnce(&mut Saved)) -> Led {
    let mut app = launch(threads, &[], change);
    app.room.offers_agents(&AGENTS);
    app.room.at_board(BoardAct::Switch { is_on: true });
    app.settle();
    let main = app.room.main_thread();
    fs::create_dir_all(app.room.scratch.file("project")).expect("the project");
    let mut led = Led { app, main };
    led.writes(main, "go");
    led
}

fn under(saved: &mut Saved, parent: u64, thread: usize) {
    saved.threads[thread - 1].parent = Some(ThreadId(parent));
}

impl Led {
    fn writes(&mut self, thread: u64, text: &str) {
        self.app.does(Intent::Open { thread });
        self.app.sends(text);
    }

    fn says(&mut self, thread: u64, text: &str) {
        self.app.update(thread, said_anew(text));
    }

    fn ends(&mut self, thread: u64) {
        self.app.update(thread, ended());
    }

    fn answers(&mut self, thread: u64, text: &str) {
        self.says(thread, text);
        let read = self.read_by(thread).pop().expect("a message to answer");
        let mark = json!({ "event": "mark", "data": { "mark": read } });
        self.app.update(thread, mark);
        self.ends(thread);
    }

    fn gives(&mut self, more: Value) -> Value {
        let mut what =
            json!({ "kind": "giveTask", "prompt": "Look into it.", "how": "investigate" });
        for (name, value) in more.as_object().expect("the fields of the call") {
            what[name] = value.clone();
        }
        self.app.call_by(self.main, &what)
    }

    fn gives_to(&mut self, thread: u64) {
        let given = self.gives(json!({ "thread": thread }));
        assert_eq!(given["failed"], json!(false), "{given}");
    }

    fn gives_new(&mut self, more: Value) -> u64 {
        let mut what = more;
        what["folder"] = json!(self.project());
        let given = self.gives(what);
        assert_eq!(given["failed"], json!(false), "{given}");
        given["about"]["thread"].as_u64().expect("the new thread")
    }

    fn project(&self) -> String {
        let project = self.app.room.scratch.file("project");
        project.display().to_string()
    }

    fn reports(&mut self, thread: u64, label: &str, line: &str) -> Value {
        let what = json!({ "kind": "report", "label": label, "line": line });
        self.app.call_by(thread, &what)
    }

    fn record(&self, thread: u64) -> &Record {
        self.app.room.record(thread).expect("the thread")
    }

    fn sent_to(&self, wanted: u64) -> Vec<Sent> {
        let heard = self.app.hand.heard.iter();
        let sent = heard.filter_map(|command| match command {
            Command::Prompt {
                thread,
                text,
                context,
                ..
            }
            | Command::Steer {
                thread,
                text,
                context,
                ..
            } if thread.0 == wanted => Some(Sent {
                text: text.clone(),
                context: context.clone().unwrap_or_default(),
            }),
            _ => None,
        });
        sent.collect()
    }

    fn last_sent_to(&self, thread: u64) -> Sent {
        self.sent_to(thread).pop().expect("a message to the agent")
    }

    fn read_by(&self, wanted: u64) -> Vec<String> {
        let heard = self.app.hand.heard.iter();
        let read = heard.filter_map(|command| match command {
            Command::Prompt { thread, uuid, .. } | Command::Steer { thread, uuid, .. }
                if thread.0 == wanted =>
            {
                Some(uuid.clone())
            }
            _ => None,
        });
        read.collect()
    }

    fn restart(self) -> Self {
        let read = self.read_by(self.main);
        let mut app = self.app.restart();
        app.hand.read = read;
        app.room.offers_agents(&AGENTS);
        app.settle();
        Self {
            app,
            main: self.main,
        }
    }
}

fn text_of(answer: &Value) -> &str {
    answer["text"].as_str().expect("the text of the answer")
}
