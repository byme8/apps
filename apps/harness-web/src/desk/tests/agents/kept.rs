use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::harness::Harness;
use crate::server::command::Command;
use crate::server::event::ConfigOption;
use crate::store::record::{GroupId, GroupRecord, NotesSeen, Record, Saved};
use crate::thread::ThreadId;
use crate::thread::message::Sender;
use crate::thread::opening::Picked;
use crate::thread::unsent::Unsent;

const NEXT: u64 = 10;
const OLD: u64 = 1;
const NOT_COMPARED: [&str; 3] = ["message", "uuid", "sent"];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Played {
    pub agents: Vec<Agent>,
    pub stores: BTreeMap<String, Kept>,
    pub rows: Vec<Row>,
}

#[derive(Clone, Deserialize)]
pub struct Agent {
    pub harness: Harness,
    pub options: Vec<ConfigOption>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Row {
    pub name: String,
    pub store: String,
    #[serde(default)]
    pub has_second: bool,
    pub steps: Vec<Step>,
    #[serde(default)]
    pub answers: Vec<Value>,
    #[serde(default)]
    pub told: Vec<Value>,
    #[serde(default)]
    pub after: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    Call(Value),
    Update { thread: u64, update: Value },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kept {
    #[serde(default)]
    groups: Vec<Group>,
    threads: Vec<Thread>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    id: u64,
    name: String,
    #[serde(default)]
    notes: String,
    #[serde(default)]
    revision: u64,
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Thread {
    id: u64,
    title: String,
    folder: PathBuf,
    harness: String,
    started: bool,
    group: Option<u64>,
    parent: Option<u64>,
    creator: Option<Sender>,
    halted: bool,
    aside: bool,
    picks: BTreeMap<String, Picked>,
    unsent: Unsent,
}

impl Default for Thread {
    fn default() -> Self {
        Self {
            id: 0,
            title: String::new(),
            folder: PathBuf::new(),
            harness: "fake".to_string(),
            started: true,
            group: None,
            parent: None,
            creator: None,
            halted: false,
            aside: false,
            picks: BTreeMap::new(),
            unsent: Unsent::default(),
        }
    }
}

impl From<&Thread> for Record {
    fn from(thread: &Thread) -> Self {
        Self {
            title: Some(thread.title.clone()),
            started: thread.started,
            group: thread.group.map(GroupId),
            parent: thread.parent.map(ThreadId),
            creator: thread.creator.clone(),
            halted: thread.halted,
            aside: thread.aside,
            picks: thread.picks.clone(),
            unsent: thread.unsent.clone(),
            ..Self::new(ThreadId(thread.id), &thread.harness, &thread.folder, OLD)
        }
    }
}

impl From<&Kept> for Saved {
    fn from(kept: &Kept) -> Self {
        let groups = kept.groups.iter().map(|group| GroupRecord {
            id: GroupId(group.id),
            name: group.name.clone(),
            collapsed: false,
            notes: group.notes.clone(),
            revision: group.revision,
            notes_by: None,
        });
        Self {
            groups: groups.collect(),
            threads: kept.threads.iter().map(Record::from).collect(),
            open: Some(ThreadId(1)),
            ..Self::starting_at(NEXT)
        }
    }
}

fn thread(record: &Record) -> Value {
    let seen = record.notes_seen;
    let seen = seen.map(|NotesSeen { group, revision }| json!([group.0, revision]));
    let queue = record.unsent.queue.iter();
    let queue: Vec<Value> = queue
        .map(|message| json!({ "text": message.text, "from": message.from }))
        .collect();
    json!({
        "id": record.id.0, "title": record.title, "harness": record.harness,
        "folder": record.folder, "started": record.started, "givenTitle": record.has_given_title,
        "group": record.group.map(|group| group.0), "parent": record.parent.map(|parent| parent.0),
        "creator": record.creator, "halted": record.halted, "aside": record.aside,
        "folded": record.folded, "picks": record.picks, "queue": queue, "notesSeen": seen,
    })
}

pub fn after(saved: &Saved) -> Value {
    let groups = saved.groups.iter().map(|group| {
        json!({
            "id": group.id.0, "name": group.name, "notes": group.notes,
            "revision": group.revision, "by": group.notes_by,
        })
    });
    json!({
        "next": saved.next,
        "groups": groups.collect::<Vec<_>>(),
        "threads": saved.threads.iter().map(thread).collect::<Vec<_>>(),
    })
}

pub fn told(command: &Command) -> Value {
    let mut told = serde_json::to_value(command).expect("a command in the protocol's shape");
    if let Some(params) = told["params"].as_object_mut() {
        for name in NOT_COMPARED {
            params.remove(name);
        }
    }
    told
}
