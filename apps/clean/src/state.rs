use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use crate::ops::{DriveInfo, FileOps};
use crate::tree::{NodeId, Tree};
use ui_kit_gpui::motion::{self, Presence, Timing, ease};

mod action;
mod apply;
mod jobs;
mod keys;
mod modes;
mod poll;
mod queries;

pub use action::{Action, Nav, WelcomeChoice};
use jobs::DeleteJob;
pub use jobs::{DeleteView, PendingDelete, ScanJob, Spawner, thread_spawner};
use modes::SortedChildren;
pub use modes::{Children, DevView, SortMode};

pub const COLUMN_TIMING: Timing = Timing {
    open: 0.20,
    close: 0.13,
};
pub const MARK_TIME: f64 = 0.18;
pub const SCREEN_TIME: f64 = 0.24;
pub const FOCUS_TIME: f64 = 0.12;
pub const HIGHLIGHT_TIME: f64 = 0.08;
pub const METER_TIME: f64 = 0.20;
pub const DELETE_PROGRESS_TIME: f64 = 0.40;
pub const DELETE_HANDOFF_TIME: f64 = 0.12;
pub const POLL_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Welcome,
    Scanning,
    Results,
}

pub struct AppState {
    pub ops: Arc<dyn FileOps>,
    pub spawn_delete: Spawner,
    pub drives: Vec<DriveInfo>,
    pub tree: Option<Tree>,
    pub view_root: NodeId,
    pub selection: Vec<NodeId>,
    pub marked: HashSet<NodeId>,
    pub sort: HashMap<NodeId, SortMode>,
    // PERF: re-sorting a 100k-entry folder every frame is too slow; cleared whenever the tree changes.
    sorted: RefCell<SortedChildren>,
    pub scan: Option<ScanJob>,
    delete: Option<DeleteJob>,
    pub delete_view: Option<DeleteView>,
    pub pending_delete: Option<PendingDelete>,
    pub scan_cancelled: bool,
    pub scan_duration: Option<Duration>,
    pub freed: u64,
    pub errors: Vec<String>,
    pub show_errors: bool,
    pub status: String,
    pub scroll_to_focus: bool,
    pub page_rows: usize,
    pub copy_request: Option<String>,
    pub now: f64,
    pub columns: Vec<Presence<NodeId>>,
    pub mark_times: HashMap<NodeId, f64>,
    pub screen: (Screen, f64),
    pub welcome_focus: usize,
    pub dev_view: DevView,
    pub reveal_after_scan: Option<std::path::PathBuf>,
}

impl AppState {
    pub fn new(ops: Arc<dyn FileOps>, drives: Vec<DriveInfo>) -> Self {
        Self {
            ops,
            spawn_delete: thread_spawner(),
            drives,
            tree: None,
            view_root: 0,
            selection: Vec::new(),
            marked: HashSet::new(),
            sort: HashMap::new(),
            sorted: RefCell::new(HashMap::new()),
            scan: None,
            delete: None,
            delete_view: None,
            pending_delete: None,
            scan_cancelled: false,
            scan_duration: None,
            freed: 0,
            errors: Vec::new(),
            show_errors: false,
            status: String::new(),
            scroll_to_focus: false,
            page_rows: 1,
            copy_request: None,
            now: 0.0,
            columns: Vec::new(),
            mark_times: HashMap::new(),
            screen: (Screen::Welcome, 0.0),
            welcome_focus: 0,
            dev_view: DevView::from_env(),
            reveal_after_scan: None,
        }
    }

    #[cfg(test)]
    pub fn with_tree(tree: Tree, ops: Arc<dyn FileOps>) -> Self {
        let mut state = Self::new(ops, Vec::new());
        state.view_root = tree.root;
        state.tree = Some(tree);
        state.screen = (Screen::Results, f64::NEG_INFINITY);
        state
    }

    pub fn busy(&self) -> bool {
        self.scan.is_some() || self.delete.is_some()
    }

    pub fn current_screen(&self) -> Screen {
        match (&self.tree, &self.scan) {
            (Some(_), _) => Screen::Results,
            (None, Some(_)) => Screen::Scanning,
            (None, None) => Screen::Welcome,
        }
    }

    pub fn screen_fade(&self) -> f32 {
        ease(self.now - self.screen.1, SCREEN_TIME)
    }

    pub fn tick(&mut self, now: f64) -> bool {
        self.now = now;
        self.mark_times.retain(|_, at| now - *at < MARK_TIME);
        let screen = self.current_screen();
        if self.screen.0 != screen {
            self.screen = (screen, now);
            self.columns.clear();
        }
        if let Some(tree) = &self.tree {
            let parents = self.column_parents();
            motion::sync(&mut self.columns, &parents, now, &COLUMN_TIMING, |parent| {
                tree.is_alive(parent)
            });
        }
        let handoff = self
            .delete_view
            .as_ref()
            .and_then(|v| v.handoff_elapsed(now));
        if handoff.is_some_and(|t| t >= 2.0 * DELETE_HANDOFF_TIME) {
            self.delete_view = None;
        }
        self.screen_fade() < 1.0
            || !self.mark_times.is_empty()
            || self.columns.iter().any(|c| c.moving(now, &COLUMN_TIMING))
            || self
                .delete_view
                .as_ref()
                .is_some_and(|v| v.fraction.moving(now) || v.ended.is_some())
    }
}
