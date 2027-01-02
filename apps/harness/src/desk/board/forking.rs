use std::collections::BTreeMap;

use crate::desk::around::forking::Copied;
use crate::desk::talk::{Opener, Talk};
use crate::desk::{Desk, WindowName};
use crate::list::model::{first_line, title_of};
use crate::store::record::Record;
use crate::store::standing::{Origin, Task};
use crate::store::tree::Place;
use crate::thread::ThreadId;
use crate::thread::message::Message;
use crate::thread::opening::Picked;

const BOX: u64 = 1 << 52;
const NOT_TALKED: &str = "There is no conversation to copy yet";
const NO_AGENT: &str = "Its agent is not available";

struct Due {
    from: ThreadId,
    message: Message,
    picked: Picked,
}

#[derive(Default)]
pub struct Forks {
    boxes: BTreeMap<ThreadId, Record>,
    due: Vec<Due>,
    pub problem: Option<String>,
}

fn box_of(thread: ThreadId) -> ThreadId {
    ThreadId(thread.0 | BOX)
}

fn beside(record: &Record) -> Place {
    match (record.parent, record.group) {
        (Some(parent), _) => Place::Under(parent),
        (None, Some(group)) => Place::Group(group),
        (None, None) => Place::Folder,
    }
}

impl Forks {
    pub fn record(&self, of_box: ThreadId) -> Option<&Record> {
        self.boxes.get(&of_box)
    }

    pub fn origin(&self, of_box: ThreadId) -> Option<ThreadId> {
        let is_box = self.boxes.contains_key(&of_box);
        is_box.then_some(ThreadId(of_box.0 & !BOX))
    }

    pub fn awaits(&self, thread: ThreadId) -> bool {
        let mut due = self.due.iter();
        due.any(|due| due.from == thread || box_of(due.from) == thread)
    }

    pub fn is_due(&self) -> bool {
        !self.due.is_empty()
    }
}

impl Desk {
    pub(super) fn forked_from(&self, record: &Record) -> Option<String> {
        let origin = record.task.as_ref()?.forked_from.as_ref()?;
        let present = self.store.thread(origin.thread);
        let title = present.map(|present| title_of(present).to_string());
        Some(title.unwrap_or_else(|| origin.title.clone()))
    }

    pub(super) fn why_no_fork(&self, record: &Record) -> Option<String> {
        let mut offered = self.harnesses.iter();
        let Some(harness) = offered.find(|harness| harness.id == record.harness) else {
            return Some(NO_AGENT.to_string());
        };
        if !harness.forking {
            return Some(format!("{} cannot copy a conversation", harness.name));
        }
        let talk = self.talks.get(&record.id).filter(|talk| talk.is_read());
        let has_session = match talk {
            Some(talk) => talk.thread.can_be_copied(),
            None => record.session.is_some(),
        };
        (!record.has_talked || !has_session).then(|| NOT_TALKED.to_string())
    }

    pub(in crate::desk) fn keeps_for_fork(&self, thread: ThreadId) -> bool {
        let is_box = self.forks.record(thread).is_some();
        self.forks.awaits(thread) || is_box && self.holds_text(thread)
    }

    pub(super) fn show_fork(&mut self, name: WindowName, thread: ThreadId) {
        let is_on = self.store.saved().apparatus.is_on;
        if !is_on || self.leaving.is_some() || self.is_asking(name) || self.waits(thread) {
            return;
        }
        let record = self.store.thread(thread);
        let can_fork = |record: &&Record| !record.is_main && !record.is_settled();
        let Some(record) = record.filter(can_fork) else {
            return;
        };
        if self.why_no_fork(record).is_some() {
            return;
        }
        self.leave_new_task(name);
        if self.open_fork_box(thread) {
            self.put_box(name, box_of(thread));
        }
    }

    fn open_fork_box(&mut self, thread: ThreadId) -> bool {
        let id = box_of(thread);
        self.open_talk(thread);
        let (Some(record), Some(talk)) = (self.store.thread(thread), self.talks.get(&thread))
        else {
            return false;
        };
        let before = self.forks.record(id);
        let has_same_agent = before.is_some_and(|before| before.harness == record.harness);
        if has_same_agent && self.talks.contains_key(&id) {
            return true;
        }
        let picked = if talk.thread.connected() {
            self.present_options(thread)
        } else {
            talk.thread.picked().clone()
        };
        let mut blank = Record::new(id, &record.harness, &record.folder, record.used);
        *blank.picked_mut() = picked;
        blank.mode_due = talk.thread.mode_due();
        blank.unsent = self.talks.get(&id).map(Talk::unsent).unwrap_or_default();
        self.forget(id);
        self.forks.boxes.insert(id, blank);
        self.open_talk_by(id, Opener::Fork)
    }

    pub(in crate::desk) fn fork_asked(&mut self, of_box: ThreadId, message: Message) {
        let (Some(from), Some(talk)) = (self.forks.origin(of_box), self.talks.get(&of_box)) else {
            return;
        };
        let picked = talk.thread.picked().clone();
        self.forks.problem = None;
        self.forks.due.push(Due {
            from,
            message,
            picked,
        });
    }

    pub(in crate::desk) fn mind_forks(&mut self) {
        let due = std::mem::take(&mut self.forks.due);
        let waited = due.len();
        for due in due {
            self.open_talk(due.from);
            let Some(talk) = self.talks.get(&due.from) else {
                self.store.discard_images(&due.message.images);
                continue;
            };
            let why = talk.unreadable().map(str::to_string);
            if talk.is_read() {
                self.fork_card(due);
            } else if let Some(why) = why {
                self.fork_failed(due, &why);
            } else {
                self.forks.due.push(due);
            }
        }
        if self.forks.due.len() < waited {
            self.drop_closed();
        }
        self.drop_boxes();
    }

    fn is_box_over(&self, of_box: ThreadId) -> bool {
        let from = self.forks.origin(of_box);
        let record = from.and_then(|from| self.store.thread(from));
        if record.is_none_or(Record::is_settled) {
            return true;
        }
        let is_needed = self.has_box(of_box) || self.keeps_for_fork(of_box);
        let has_work = |talk: &Talk| is_needed || talk.is_adding() || talk.has_to_deliver();
        !self.talks.get(&of_box).is_some_and(has_work)
    }

    fn drop_boxes(&mut self) {
        let boxes = self.forks.boxes.keys().copied();
        let over: Vec<ThreadId> = boxes.filter(|of_box| self.is_box_over(*of_box)).collect();
        for of_box in over {
            self.leave_box(of_box);
            if let Some(talk) = self.talks.get(&of_box) {
                self.store.discard_images(&talk.unsent().images);
                self.forget(of_box);
            }
            self.forks.boxes.remove(&of_box);
        }
    }

    fn fork_card(&mut self, due: Due) {
        let Some(record) = self.store.thread(due.from) else {
            return;
        };
        let title = title_of(record).to_string();
        let task = Task {
            after: Vec::new(),
            forked_from: Some(Origin {
                thread: due.from,
                title: title.clone(),
            }),
        };
        let copied = Copied {
            title: first_line(&due.message.text).unwrap_or_else(|| format!("Copy of {title}")),
            place: beside(record),
            picked: due.picked.clone(),
            mode_due: None,
            first: due.message.clone(),
            task: Some(task),
            needs_session: true,
        };
        if self.copy_thread(due.from, copied).is_none() {
            self.fork_failed(due, NOT_TALKED);
        }
    }

    fn fork_failed(&mut self, due: Due, why: &str) {
        let title = self.store.thread(due.from).map(title_of);
        let title = title.unwrap_or_default().to_string();
        if let Some(talk) = self.talk_mut(box_of(due.from)) {
            talk.give_back(due.message);
        }
        let why = why.trim_end_matches('.');
        self.forks.problem = Some(format!(
            "\u{201C}{title}\u{201D} was not forked. {why}. Your text is kept: press Fork on its card."
        ));
    }
}
