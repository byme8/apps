use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use crate::thread::ThreadId;
use crate::thread::message::{ImageFile, SendMode};
use crate::thread::opening::Picked;
use crate::thread::unsent::Unsent;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GroupId(pub u64);

#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub next: u64,
    pub last_harness: Option<String>,
    pub send_mode: BTreeMap<String, SendMode>,
    pub sidebar_width: Option<f32>,
    pub hides_details: bool,
    pub groups: Vec<GroupRecord>,
    pub folders: Vec<PathBuf>,
    pub folder_filter: Vec<PathBuf>,
    pub collapsed_folders: Vec<PathBuf>,
    pub tabs: Vec<TabRecord>,
    pub active_tab: Option<ThreadId>,
    pub threads: Vec<Record>,
}

impl Default for Saved {
    fn default() -> Self {
        Self::starting_at(1)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupRecord {
    pub id: GroupId,
    pub name: String,
    pub collapsed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabRecord {
    pub thread: ThreadId,
    pub pinned: bool,
    pub preview: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub id: ThreadId,
    pub harness: String,
    pub folder: PathBuf,
    pub session: Option<String>,
    pub title: Option<String>,
    pub started: bool,
    pub settled: bool,
    pub unseen: bool,
    pub group: Option<GroupId>,
    pub created: u64,
    pub used: u64,
    pub picks: BTreeMap<String, Picked>,
    pub unsent: Unsent,
}

impl Record {
    pub fn new(id: ThreadId, harness: &str, folder: &Path, at: u64) -> Self {
        Self {
            id,
            harness: harness.to_string(),
            folder: folder.to_path_buf(),
            session: None,
            title: None,
            started: false,
            settled: false,
            unseen: false,
            group: None,
            created: at,
            used: at,
            picks: BTreeMap::new(),
            unsent: Unsent::default(),
        }
    }

    pub fn picked(&self) -> Picked {
        self.picks.get(&self.harness).cloned().unwrap_or_default()
    }

    pub fn picked_mut(&mut self) -> &mut Picked {
        self.picks.entry(self.harness.clone()).or_default()
    }

    pub fn images(&self) -> impl Iterator<Item = &ImageFile> {
        self.unsent.all_images()
    }

    pub fn kept(&self) -> bool {
        self.started || !self.unsent.is_empty()
    }

    pub fn is_stored_as(&self, other: &Self) -> bool {
        let Self {
            id,
            harness,
            folder,
            session: _,
            title,
            started,
            settled,
            unseen,
            group,
            created,
            used,
            picks,
            unsent,
        } = self;
        let is_same_thread = *id == other.id && *harness == other.harness;
        let is_same_place = *folder == other.folder && *group == other.group;
        let is_same_state = (*started, *settled, *unseen, *created, *used)
            == (
                other.started,
                other.settled,
                other.unseen,
                other.created,
                other.used,
            );
        let is_same_text = *title == other.title && *unsent == other.unsent;
        is_same_thread && is_same_place && is_same_state && is_same_text && *picks == other.picks
    }
}

impl Saved {
    pub fn starting_at(next: u64) -> Self {
        Self {
            next,
            last_harness: None,
            send_mode: BTreeMap::new(),
            sidebar_width: None,
            hides_details: false,
            groups: Vec::new(),
            folders: Vec::new(),
            folder_filter: Vec::new(),
            collapsed_folders: Vec::new(),
            tabs: Vec::new(),
            active_tab: None,
            threads: Vec::new(),
        }
    }

    pub fn repair(&mut self) {
        let ids: HashSet<ThreadId> = self.threads.iter().map(|t| t.id).collect();
        let newest_thread = self.threads.iter().map(|t| t.id.0).max().unwrap_or(0);
        let newest_group = self.groups.iter().map(|g| g.id.0).max().unwrap_or(0);
        self.next = self.next.max(newest_thread + 1).max(newest_group + 1);
        let groups: HashSet<_> = self.groups.iter().map(|g| g.id).collect();
        for thread in &mut self.threads {
            if thread.group.is_some_and(|g| !groups.contains(&g)) {
                thread.group = None;
            }
        }
        let mut seen = HashSet::new();
        self.tabs
            .retain(|t| ids.contains(&t.thread) && seen.insert(t.thread));
        self.active_tab = self.active_tab.filter(|t| ids.contains(t));
    }
}
