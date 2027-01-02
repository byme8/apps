use std::path::{Path, PathBuf};

use super::record::Record;
use super::standing::{Standing, Task};
use super::tree::Place;
use super::{Store, now};
use crate::thread::ThreadId;
use crate::thread::message::Message;
use crate::thread::opening::Picked;
use crate::thread::unsent::Unsent;

pub struct NewThread {
    pub harness: String,
    pub folder: PathBuf,
    pub picked: Picked,
    pub title: String,
    pub has_given_title: bool,
    pub place: Place,
    pub first: Message,
    pub task: Option<Task>,
}

impl Store {
    fn next_id(&mut self) -> ThreadId {
        let id = ThreadId(self.saved.next);
        self.saved.next += 1;
        id
    }

    pub fn new_thread(&mut self, harness: &str, folder: &Path) -> ThreadId {
        let id = self.next_id();
        self.saved.last_harness = Some(harness.to_string());
        let mut record = Record::new(id, harness, folder, now());
        let default = self.saved.default_modes.get(harness);
        record.begin_in(default.map(String::as_str));
        self.saved.threads.push(record);
        self.send_one(id);
        id
    }

    pub fn make_main(&mut self, harness: &str, folder: &Path, title: &str) -> ThreadId {
        let id = self.next_id();
        let mut record = Record::new(id, harness, folder, now());
        record.started = true;
        record.title = Some(title.to_string());
        record.has_given_title = true;
        record.is_main = true;
        let default = self.saved.default_modes.get(harness);
        record.begin_in(default.map(String::as_str));
        self.saved.threads.push(record);
        self.saved.apparatus.main = Some(id);
        self.send_all();
        id
    }

    pub fn start_thread(&mut self, new: NewThread) -> ThreadId {
        let id = self.next_id();
        let mut record = Record::new(id, &new.harness, &new.folder, now());
        record.started = true;
        record.title = Some(new.title);
        record.has_given_title = new.has_given_title;
        new.place.put(&mut record);
        record.creator.clone_from(&new.first.from);
        if new.task.as_ref().is_some_and(|task| !task.is_due()) {
            record.standing = Standing::Waiting;
        }
        record.task = new.task;
        *record.picked_mut() = new.picked;
        record.unsent = Unsent {
            queue: vec![new.first],
            ids: vec![None],
            ..Unsent::default()
        };
        self.saved.threads.push(record);
        self.send_one(id);
        id
    }

    pub fn thread(&self, id: ThreadId) -> Option<&Record> {
        self.saved.threads.iter().find(|t| t.id == id)
    }

    pub fn edit(&mut self, id: ThreadId, edit: impl FnOnce(&mut Record)) {
        if let Some(record) = self.saved.threads.iter_mut().find(|t| t.id == id) {
            edit(record);
            self.send_one(id);
        }
    }

    pub fn remove(&mut self, id: ThreadId) {
        let Some(at) = self.saved.threads.iter().position(|t| t.id == id) else {
            return;
        };
        let record = self.saved.threads.remove(at);
        self.saved.lift_below(&record);
        self.saved.open = self.saved.open.filter(|open| *open != id);
        self.handed.forget(id);
        self.send_all();
        let files = record.images().cloned().collect();
        self.conversations().remove(id, files);
    }
}
