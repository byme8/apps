use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::SystemTime;

pub const MAX_STEPS: usize = 5_000;
pub const LARGE: &str = "larger than 5 MB";
pub const UNREADABLE: &str = "could not be read";
pub const IGNORED: &str = "was ignored";
pub const UNSEEN: &str = "older than its first appearance here";
pub const DROPPED: &str = "dropped to save memory";

#[derive(Clone)]
pub enum Data {
    Absent,
    Held(Arc<[u8]>),
    Stored,
    Missing(&'static str),
}

#[derive(Clone)]
pub struct Content {
    pub ids: Vec<String>,
    pub data: Data,
    pub mode: Option<u32>,
}

impl Content {
    pub fn absent() -> Self {
        Content {
            ids: Vec::new(),
            data: Data::Absent,
            mode: None,
        }
    }

    pub fn stored(blob: String) -> Self {
        Content {
            ids: vec![blob],
            data: Data::Stored,
            mode: None,
        }
    }

    pub fn of_head(blob: Option<String>) -> Self {
        blob.map_or_else(Content::absent, Content::stored)
    }

    pub fn missing(reason: &'static str, ids: Vec<String>) -> Self {
        Content {
            ids,
            data: Data::Missing(reason),
            mode: None,
        }
    }

    pub fn is_absent(&self) -> bool {
        matches!(self.data, Data::Absent)
    }

    pub fn hidden(&self) -> bool {
        matches!(self.data, Data::Missing(IGNORED | UNSEEN))
    }

    pub fn unreadable(&self) -> bool {
        matches!(self.data, Data::Missing(UNREADABLE))
    }

    pub fn same(&self, other: &Content) -> bool {
        (self.is_absent() && other.is_absent()) || self.ids.iter().any(|id| other.ids.contains(id))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stamp {
    #[default]
    Nothing,
    Link,
    Unknown,
    File(u64, SystemTime),
}

impl Stamp {
    pub fn same(self, other: Stamp) -> bool {
        self == other && self != Stamp::Unknown
    }
}

#[derive(Clone)]
pub struct KnownFile {
    pub content: Content,
    pub stamp: Stamp,
    pub head_blob: Option<String>,
    pub ignored: bool,
}

#[derive(Clone, Default)]
pub struct Known {
    pub head: Option<String>,
    pub branch: Option<String>,
    pub stash: Option<String>,
    pub reflog_top: Option<String>,
    pub exclude: Stamp,
    pub at: Option<SystemTime>,
    pub files: BTreeMap<String, KnownFile>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Edit,
    Git,
    Away,
    Restore,
}

#[derive(Clone)]
pub struct Written {
    pub change: FileChange,
    pub stamp: Stamp,
}

#[derive(Clone)]
pub enum Op {
    Checkout,
    Commit,
    CherryPick,
    CherryPickAbort,
    Pull,
    Merge,
    Restore { label: String, files: Vec<Written> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Added,
    Modified,
    Deleted,
}

#[derive(Clone)]
pub struct FileChange {
    pub path: String,
    pub before: Content,
    pub after: Content,
}

impl FileChange {
    pub fn change(&self) -> Change {
        let appeared = self.before.is_absent() || matches!(self.before.data, Data::Missing(UNSEEN));
        match (appeared, self.after.is_absent()) {
            (true, _) => Change::Added,
            (_, true) => Change::Deleted,
            _ => Change::Modified,
        }
    }
}

pub struct Draft {
    pub kind: Kind,
    pub label: String,
    pub changes: Vec<FileChange>,
}

pub struct Step {
    pub id: u64,
    pub time: i64,
    pub kind: Kind,
    pub label: String,
    pub changes: Vec<FileChange>,
}

impl Step {
    pub fn title(&self) -> String {
        if !self.label.is_empty() {
            return self.label.clone();
        }
        let Some(first) = self.changes.first() else {
            return String::new();
        };
        let name = first.path.rsplit('/').next().unwrap_or(&first.path);
        match self.changes.len() {
            1 => name.to_string(),
            n => format!("{name} +{}", n - 1),
        }
    }
}

pub struct History {
    pub known: Arc<Known>,
    pub steps: Vec<Step>,
    pub start: i64,
}

impl History {
    pub fn new(known: Known, start: i64) -> Self {
        History {
            known: Arc::new(known),
            steps: Vec::new(),
            start,
        }
    }

    pub fn push(&mut self, id: u64, time: i64, draft: Draft) {
        self.steps.push(Step {
            id,
            time,
            kind: draft.kind,
            label: draft.label,
            changes: draft.changes,
        });
        if self.steps.len() > MAX_STEPS {
            let over = self.steps.len() - MAX_STEPS;
            let last = self.steps.drain(..over).next_back();
            self.start = last.map_or(self.start, |s| s.time);
        }
    }

    pub fn step(&self, id: u64) -> Option<&Step> {
        self.steps
            .binary_search_by_key(&id, |s| s.id)
            .ok()
            .map(|i| &self.steps[i])
    }
}
