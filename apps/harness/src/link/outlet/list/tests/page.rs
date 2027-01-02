use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use flume::Receiver;

use crate::harness::names::Names;
use crate::link::around::together::Placed;
use crate::link::change::{Appearance, Batch, Change};
use crate::link::outlet::parts::Parts;
use crate::link::outlet::{Look, Outlet};
use crate::link::scope::Scope;
use crate::link::shown::{Beside, row};
use crate::link::standing::{Composed, Standing};
use crate::link::threads::{Dialog, Folder, ListEntry, ListItem, Mark, Note, ThreadItem};
use crate::server::event::Chunk;
use crate::thread::transcript::{Speaker, Transcript};

pub struct Page {
    pub outlet: Outlet,
    pub batches: Receiver<Batch>,
    folders: Vec<Folder>,
    pub is_listed: bool,
    pub list: Vec<ListEntry>,
    pub names: Arc<Names>,
    pub note: Option<Note>,
    pub dialog: Option<Dialog>,
    pub thread: u64,
    pub transcript: Transcript,
}

pub fn thread(id: u64) -> ListEntry {
    let item = ThreadItem {
        id,
        title: format!("Thread {id}"),
        folder: None,
        agent: "Fake agent".to_string(),
        used: id,
        is_draft: false,
        mark: Mark::None,
        unavailable: None,
        has_session: true,
        has_unsent: false,
        asks_before_removal: false,
        level: 0,
        placed: Placed::default(),
        group_name: None,
    };
    ListEntry {
        key: format!("t:{id}"),
        item: ListItem::Thread(Box::new(item)),
    }
}

pub fn marked(id: u64, mark: Mark) -> ListEntry {
    let mut entry = thread(id);
    if let ListItem::Thread(thread) = &mut entry.item {
        thread.mark = mark;
    }
    entry
}

impl Page {
    pub fn new(threads: u64) -> Self {
        let (sender, batches) = flume::unbounded();
        Self {
            outlet: Outlet::new(Box::new(move |batch| sender.send(batch).is_ok())),
            batches,
            folders: Vec::new(),
            is_listed: true,
            list: (1..=threads).map(thread).collect(),
            names: Arc::default(),
            note: None,
            dialog: None,
            thread: 1,
            transcript: Transcript::default(),
        }
    }

    pub fn show(&mut self) -> bool {
        let scope = Scope {
            thread: self.thread,
            sub_agent: None,
        };
        self.outlet.show(&Look {
            appearance: Appearance::Dark,
            sidebar_width: 256,
            folders: &self.folders,
            is_listed: self.is_listed,
            list: &self.list,
            names: &self.names,
            note: self.note.as_ref(),
            dialog: self.dialog.as_ref(),
            parts: &Parts::default(),
            head: None,
            standing: &Standing::default(),
            composed: &Composed::default(),
            scope: Some(&scope),
            entries: self.transcript.entries(),
            changes: self.transcript.changes(),
            shape: &Arc::default(),
            draw: &|entry| row(&entry.content, Beside::default()),
            drawn: &|_| 0,
            bodies: &BTreeMap::new(),
        })
    }

    pub fn shown(&mut self) -> Option<Batch> {
        assert!(self.show());
        let batch = self.batches.try_recv().ok();
        assert!(self.batches.is_empty(), "more than one batch");
        batch
    }

    pub fn begun(threads: u64) -> Self {
        let mut page = Self::new(threads);
        page.shown().expect("the first batch");
        page
    }

    pub fn say(&mut self, text: &str) {
        let chunk = Chunk {
            message_id: None,
            text: text.to_string(),
            is_output: false,
        };
        self.transcript.join(Speaker::Agent, chunk);
    }
}

#[derive(Default)]
pub struct Copy {
    number: u32,
    items: HashMap<String, ListItem>,
    order: Vec<String>,
}

impl Copy {
    pub fn take(&mut self, batch: Batch) -> bool {
        if !batch.whole && batch.number != self.number + 1 {
            return false;
        }
        self.number = batch.number;
        for change in batch.changes {
            match change {
                Change::List { items, .. } => {
                    self.order = items.iter().map(|entry| entry.key.clone()).collect();
                    self.items = items.into_iter().map(|one| (one.key, one.item)).collect();
                }
                Change::ListItem { entry } => {
                    self.items.insert(entry.key, entry.item);
                }
                Change::ListOrder { keys } => {
                    self.items.retain(|key, _| keys.contains(key));
                    self.order = keys;
                }
                _ => {}
            }
        }
        true
    }

    pub fn list(&self) -> Vec<ListEntry> {
        let entry = |key: &String| ListEntry {
            key: key.clone(),
            item: self.items[key].clone(),
        };
        self.order.iter().map(entry).collect()
    }
}

pub fn kinds(batch: &Batch) -> Vec<String> {
    let kind = |change: &Change| {
        let written = serde_json::to_value(change).expect("a change as JSON");
        written["kind"].as_str().expect("its kind").to_string()
    };
    batch.changes.iter().map(kind).collect()
}
