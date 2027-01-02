use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::harness::level::Level;
use crate::server::event::OptionValue;
use crate::store::boards::Boards;
use crate::store::standing::{Apparatus, Briefing, Placing, Standing, Task};
use crate::thread::ThreadId;
use crate::thread::message::{ImageFile, SendMode, Sender};
use crate::thread::opening::Picked;
use crate::thread::options::MODE;
use crate::thread::unsent::Unsent;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GroupId(pub u64);

#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub next: u64,
    pub last_harness: Option<String>,
    pub send_mode: BTreeMap<String, SendMode>,
    pub default_modes: BTreeMap<String, String>,
    pub sidebar_width: Option<f32>,
    pub side_panel_width: Option<u32>,
    pub hides_details: bool,
    pub groups: Vec<GroupRecord>,
    pub folders: Vec<PathBuf>,
    pub folder_filter: Vec<PathBuf>,
    pub collapsed_folders: Vec<PathBuf>,
    pub symbol_folders: Vec<PathBuf>,
    pub apparatus: Apparatus,
    pub boards: Boards,
    pub open: Option<ThreadId>,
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
    pub notes: String,
    pub revision: u64,
    pub notes_by: Option<Sender>,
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
    pub parent: Option<ThreadId>,
    pub creator: Option<Sender>,
    pub folded: bool,
    pub aside: bool,
    pub halted: bool,
    pub has_given_title: bool,
    pub notes_seen: Option<NotesSeen>,
    pub mode_due: Option<Level>,
    pub standing: Standing,
    pub line: String,
    pub since: u64,
    pub placing: Placing,
    pub has_talked: bool,
    pub task: Option<Task>,
    pub briefing: Arc<Briefing>,
    pub is_main: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotesSeen {
    pub group: GroupId,
    pub revision: u64,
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
            parent: None,
            creator: None,
            folded: false,
            aside: false,
            halted: false,
            has_given_title: false,
            notes_seen: None,
            mode_due: None,
            standing: Standing::Reply,
            line: String::new(),
            since: at,
            placing: Placing::default(),
            has_talked: false,
            task: None,
            briefing: Arc::default(),
            is_main: false,
        }
    }

    pub fn picked(&self) -> Picked {
        self.picks.get(&self.harness).cloned().unwrap_or_default()
    }

    pub fn picked_mut(&mut self) -> &mut Picked {
        self.picks.entry(self.harness.clone()).or_default()
    }

    pub fn begin_in(&mut self, default: Option<&str>) {
        if let Some(mode) = default {
            let picked = self.picked_mut();
            picked
                .entry(MODE.to_string())
                .or_insert_with(|| OptionValue::Choice(mode.to_string()));
        }
    }

    pub fn images(&self) -> impl Iterator<Item = &ImageFile> {
        self.unsent.all_images()
    }

    pub fn kept(&self) -> bool {
        self.started || self.has_given_title || !self.unsent.is_empty()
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
            parent,
            creator,
            folded,
            aside,
            halted,
            has_given_title,
            notes_seen,
            mode_due,
            standing,
            line,
            since,
            placing,
            has_talked,
            task,
            briefing,
            is_main: _,
        } = self;
        let is_same_thread = *id == other.id && *harness == other.harness;
        let is_same_place =
            *folder == other.folder && *group == other.group && *parent == other.parent;
        let is_same_origin = *creator == other.creator && *has_given_title == other.has_given_title;
        let is_same_standing = (*folded, *aside, *halted, *notes_seen)
            == (other.folded, other.aside, other.halted, other.notes_seen);
        let is_same_state = (*started, *settled, *unseen, *created, *used)
            == (
                other.started,
                other.settled,
                other.unseen,
                other.created,
                other.used,
            );
        let is_same_course = (*standing, line, *since, *has_talked)
            == (other.standing, &other.line, other.since, other.has_talked);
        let is_same_task =
            (placing, task, briefing) == (&other.placing, &other.task, &other.briefing);
        let is_same_text = *title == other.title && *unsent == other.unsent;
        let is_same_content =
            is_same_state && is_same_text && *picks == other.picks && *mode_due == other.mode_due;
        is_same_thread
            && is_same_place
            && is_same_origin
            && is_same_standing
            && is_same_course
            && is_same_task
            && is_same_content
    }
}

impl Saved {
    pub fn starting_at(next: u64) -> Self {
        Self {
            next,
            last_harness: None,
            send_mode: BTreeMap::new(),
            default_modes: BTreeMap::new(),
            sidebar_width: None,
            side_panel_width: None,
            hides_details: false,
            groups: Vec::new(),
            folders: Vec::new(),
            folder_filter: Vec::new(),
            collapsed_folders: Vec::new(),
            symbol_folders: Vec::new(),
            apparatus: Apparatus::default(),
            boards: Boards::default(),
            open: None,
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
        self.open = self.open.filter(|t| ids.contains(t));
        self.apparatus.main = self.apparatus.main.filter(|t| ids.contains(t));
        for thread in &mut self.threads {
            thread.is_main = Some(thread.id) == self.apparatus.main;
        }
        self.mend_trees();
    }
}
