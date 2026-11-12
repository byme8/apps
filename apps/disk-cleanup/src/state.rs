use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::ops::Deref;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use ui_kit_gpui::motion::{self, Presence, Timing, Tween, ease};
use crate::ops::{self, DriveInfo, FileOps, format_count};
use crate::scanner::{self, Progress, ScanNode};
use crate::tree::{NodeId, Tree};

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

pub struct ScanJob {
    pub path: PathBuf,
    pub target: Option<NodeId>,
    pub progress: Arc<Progress>,
    rx: Receiver<ScanNode>,
    pub started: Instant,
}

struct DeleteJob {
    rx: Receiver<(NodeId, PathBuf, Result<(), String>)>,
    sizes: HashMap<NodeId, u64>,
    progress: DeleteProgress,
    permanent: bool,
    removed: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct DeleteProgress {
    pub total: usize,
    pub done: usize,
    pub total_bytes: u64,
    pub deleted_bytes: u64,
}

impl DeleteProgress {
    pub fn fraction(&self) -> f64 {
        if self.total_bytes > 0 {
            self.deleted_bytes as f64 / self.total_bytes as f64
        } else {
            self.done as f64 / self.total.max(1) as f64
        }
    }
}

pub struct DeleteView {
    pub progress: DeleteProgress,
    pub fraction: Tween,
    pub ended: Option<f64>,
}

impl DeleteView {
    pub fn handoff_elapsed(&self, now: f64) -> Option<f64> {
        let ended = self.ended?;
        Some(now - ended.max(self.fraction.settles_at())).filter(|t| *t >= 0.0)
    }

    pub fn shown(&self, now: f64) -> (f32, u64) {
        let fraction = self.fraction.value(now);
        let bytes = if self.fraction.moving(now) {
            (fraction * self.progress.total_bytes as f64).round() as u64
        } else {
            self.progress.deleted_bytes
        };
        (fraction as f32, bytes)
    }
}

pub struct PendingDelete {
    pub items: Vec<NodeId>,
    pub permanent: bool,
    pub confirm_risky: bool,
}

pub enum Action {
    Select { col: usize, id: NodeId },
    Open(NodeId),
    Reveal(NodeId),
    ToggleMark(NodeId),
    FocusHere(NodeId),
    GoTo(NodeId),
    Rescan(NodeId),
    Delete(Vec<NodeId>, bool),
    CopyPath(NodeId),
    CycleSort { folder: NodeId, reveal_focus: bool },
    ClearMarked,
    Scan(PathBuf),
    RescanAll,
    CancelScan,
    ConfirmDelete,
    CancelDelete,
    SetPermanent(bool),
    SetConfirmRisky(bool),
    ShowErrors(bool),
    ClearErrors,
}

impl Action {
    pub fn needs_idle(&self) -> bool {
        matches!(
            self,
            Self::Delete(..) | Self::ConfirmDelete | Self::Rescan(_) | Self::RescanAll | Self::Scan(_)
        )
    }

    pub fn is_dialog(&self) -> bool {
        matches!(
            self,
            Self::ConfirmDelete | Self::CancelDelete | Self::SetPermanent(_) | Self::SetConfirmRisky(_)
        )
    }

    pub fn node_ids(&self) -> impl Iterator<Item = NodeId> + '_ {
        let (one, many): (Option<NodeId>, &[NodeId]) = match self {
            Self::Select { id, .. }
            | Self::Open(id)
            | Self::Reveal(id)
            | Self::ToggleMark(id)
            | Self::FocusHere(id)
            | Self::GoTo(id)
            | Self::Rescan(id)
            | Self::CopyPath(id)
            | Self::CycleSort { folder: id, .. } => (Some(*id), &[]),
            Self::Delete(items, _) => (None, items),
            _ => (None, &[]),
        };
        one.into_iter().chain(many.iter().copied())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nav {
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
}

pub enum WelcomeChoice {
    Drive(PathBuf),
    PickFolder,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum DevView {
    #[default]
    Off,
    Structure,
    Issues,
}

impl DevView {
    pub const VARIABLE: &str = "UI_KIT_INSPECT";

    pub fn from_env() -> Self {
        match std::env::var(Self::VARIABLE)
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "structure" => Self::Structure,
            "issues" => Self::Issues,
            _ => Self::Off,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Structure,
            Self::Structure => Self::Issues,
            Self::Issues => Self::Off,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum SortMode {
    #[default]
    Size,
    Name,
    Modified,
}

impl SortMode {
    pub fn next(self) -> Self {
        match self {
            Self::Size => Self::Name,
            Self::Name => Self::Modified,
            Self::Modified => Self::Size,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Size => "Size ↓",
            Self::Name => "Name",
            Self::Modified => "Modified ↓",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Self::Size => "size, largest first",
            Self::Name => "name, A to Z",
            Self::Modified => "date modified, newest first",
        }
    }
}

type SortedChildren = HashMap<NodeId, (SortMode, Rc<[NodeId]>)>;

pub type Job = Box<dyn FnOnce() + Send>;
pub type Spawner = Rc<dyn Fn(Job)>;

pub fn thread_spawner() -> Spawner {
    Rc::new(|job| {
        std::thread::spawn(job);
    })
}

pub enum Children<'t> {
    Tree(&'t [NodeId]),
    Sorted(Rc<[NodeId]>),
}

impl Deref for Children<'_> {
    type Target = [NodeId];

    fn deref(&self) -> &[NodeId] {
        match self {
            Children::Tree(ids) => ids,
            Children::Sorted(ids) => ids,
        }
    }
}

fn sort_children(tree: &Tree, ids: &[NodeId], mode: SortMode) -> Vec<NodeId> {
    let mut ids = ids.to_vec();
    match mode {
        SortMode::Size => {}
        SortMode::Name => ids.sort_by_cached_key(|&id| tree.get(id).name.to_lowercase()),
        SortMode::Modified => ids.sort_by_key(|&id| Reverse(tree.get(id).modified)),
    }
    ids
}

fn inside_any(tree: &Tree, set: &HashSet<NodeId>, id: NodeId) -> bool {
    let mut cur = tree.get(id).parent;
    while let Some(p) = cur {
        if set.contains(&p) {
            return true;
        }
        cur = tree.get(p).parent;
    }
    false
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
        let handoff = self.delete_view.as_ref().and_then(|v| v.handoff_elapsed(now));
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

    pub fn start_scan(&mut self, path: PathBuf, target: Option<NodeId>) {
        if self.busy() {
            return;
        }
        let progress = Arc::new(Progress::default());
        let (tx, rx) = mpsc::channel();
        let p = progress.clone();
        let scan_path = path.clone();
        std::thread::spawn(move || {
            let node = scanner::scan(&scan_path, &p);
            let _ = tx.send(node);
        });
        if target.is_none() {
            self.tree = None;
            self.selection.clear();
            self.marked.clear();
            self.sort.clear();
            self.sorted.get_mut().clear();
            self.view_root = 0;
        }
        self.status = format!("Scanning {}…", path.display());
        self.scan = Some(ScanJob {
            path,
            target,
            progress,
            rx,
            started: Instant::now(),
        });
    }

    pub fn cancel_scan(&self) {
        if let Some(job) = &self.scan {
            job.progress.cancel.store(true, Ordering::Relaxed);
        }
    }

    pub fn poll_jobs(&mut self) {
        if let Some(job) = &self.scan {
            match job.rx.try_recv() {
                Ok(node) => {
                    let job = self.scan.take().unwrap();
                    let cancelled = job.progress.cancelled();
                    let elapsed = job.started.elapsed();
                    self.sorted.get_mut().clear();
                    match job.target {
                        Some(id) if self.tree.as_ref().is_some_and(|t| t.is_alive(id)) => {
                            let tree = self.tree.as_mut().unwrap();
                            tree.graft(id, node);
                            self.prune_dead();
                        }
                        Some(_) => {}
                        None => {
                            let mut node = node;
                            node.name = job.path.to_string_lossy().into_owned();
                            let tree = Tree::from_scan(job.path.clone(), node);
                            self.view_root = tree.root;
                            self.tree = Some(tree);
                            self.scan_cancelled = cancelled;
                            self.scan_duration = Some(elapsed);
                        }
                    }
                    let errs = job.progress.errors.load(Ordering::Relaxed);
                    self.status = format!(
                        "Scanned {} in {:.1}s{}{}",
                        job.path.display(),
                        elapsed.as_secs_f32(),
                        if errs > 0 {
                            format!(" — {} folders could not be read", format_count(errs))
                        } else {
                            String::new()
                        },
                        if cancelled { " (cancelled, partial)" } else { "" },
                    );
                }
                Err(TryRecvError::Disconnected) => {
                    self.scan = None;
                    self.status = "Scan failed".into();
                }
                Err(TryRecvError::Empty) => {}
            }
        }

        if let Some(job) = &mut self.delete {
            let mut finished = Vec::new();
            loop {
                match job.rx.try_recv() {
                    Ok(r) => {
                        job.progress.done += 1;
                        if r.2.is_ok() {
                            job.removed += 1;
                            job.progress.deleted_bytes += job.sizes.get(&r.0).copied().unwrap_or(0);
                        }
                        finished.push(r);
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        job.progress.done = job.progress.total;
                        break;
                    }
                }
            }
            let permanent = job.permanent;
            let complete = job.progress.done >= job.progress.total;
            let none_removed = job.removed == 0;
            let total = job.progress.total;
            if let Some(view) = &mut self.delete_view {
                view.progress = job.progress;
                view.fraction.set(job.progress.fraction(), self.now);
                if complete {
                    view.ended = Some(self.now);
                }
            }
            for (id, path, result) in finished {
                match result {
                    Ok(()) => {
                        if let Some(tree) = &mut self.tree
                            && tree.is_alive(id)
                        {
                            self.freed += tree.get(id).size;
                            tree.remove(id);
                            self.sorted.get_mut().clear();
                        }
                        self.status = format!(
                            "{} {}",
                            if permanent { "Deleted" } else { "Moved to Recycle Bin:" },
                            path.display()
                        );
                    }
                    Err(e) => {
                        self.errors.push(format!("{}: {e}", path.display()));
                        self.show_errors = true;
                    }
                }
            }
            self.prune_dead();
            if complete {
                self.delete = None;
                if none_removed {
                    self.status = format!(
                        "{} {} could not be removed",
                        format_count(total as u64),
                        if total == 1 { "item" } else { "items" }
                    );
                }
            }
        }
    }

    fn prune_dead(&mut self) {
        let Some(tree) = &self.tree else { return };
        if !tree.is_alive(self.view_root) {
            self.view_root = tree.root;
        }
        if let Some(pos) = self.selection.iter().position(|&s| !tree.is_alive(s)) {
            self.selection.truncate(pos);
        }
        self.marked.retain(|&m| tree.is_alive(m));
        self.sort.retain(|&folder, _| tree.is_alive(folder));
    }

    fn request_delete(&mut self, items: Vec<NodeId>, permanent: bool) {
        let Some(tree) = &self.tree else { return };
        let mut items: Vec<NodeId> = items
            .into_iter()
            .filter(|&i| tree.is_alive(i) && i != tree.root)
            .collect();
        items.sort_unstable();
        items.dedup();
        let set: HashSet<NodeId> = items.iter().copied().collect();
        items.retain(|&i| !inside_any(tree, &set, i));
        items.sort_by_key(|&i| Reverse(tree.get(i).size));
        if !items.is_empty() {
            self.pending_delete = Some(PendingDelete {
                items,
                permanent,
                confirm_risky: false,
            });
        }
    }

    fn start_delete(&mut self, items: Vec<NodeId>, permanent: bool) {
        let Some(tree) = &self.tree else { return };
        let jobs: Vec<(NodeId, PathBuf)> = items.iter().map(|&i| (i, tree.path(i))).collect();
        let sizes: HashMap<NodeId, u64> = items.iter().map(|&i| (i, tree.get(i).size)).collect();
        let progress = DeleteProgress {
            total: jobs.len(),
            done: 0,
            total_bytes: sizes.values().sum(),
            deleted_bytes: 0,
        };
        let (tx, rx) = mpsc::channel();
        let total = jobs.len();
        let ops = self.ops.clone();
        (self.spawn_delete)(Box::new(move || {
            for (id, path) in jobs {
                let r = ops.delete(&path, permanent);
                if tx.send((id, path, r)).is_err() {
                    break;
                }
            }
        }));
        self.status = format!(
            "Deleting {} {}…",
            format_count(total as u64),
            if total == 1 { "item" } else { "items" }
        );
        self.delete = Some(DeleteJob {
            rx,
            sizes,
            progress,
            permanent,
            removed: 0,
        });
        self.delete_view = Some(DeleteView {
            progress,
            fraction: Tween::new(0.0, DELETE_PROGRESS_TIME),
            ended: None,
        });
    }

    pub fn apply(&mut self, action: Action) {
        if self.busy() && action.needs_idle() {
            return;
        }
        if self.pending_delete.is_some() && !action.is_dialog() {
            return;
        }
        match action {
            Action::Scan(path) => return self.start_scan(path, None),
            Action::CancelScan => return self.cancel_scan(),
            Action::ShowErrors(show) => return self.show_errors = show,
            Action::ClearErrors => {
                self.errors.clear();
                self.show_errors = false;
                return;
            }
            Action::CancelDelete => return self.pending_delete = None,
            Action::SetPermanent(on) => {
                if let Some(p) = &mut self.pending_delete {
                    p.permanent = on;
                }
                return;
            }
            Action::SetConfirmRisky(on) => {
                if let Some(p) = &mut self.pending_delete {
                    p.confirm_risky = on;
                }
                return;
            }
            Action::ConfirmDelete => {
                if self.can_confirm()
                    && let Some(p) = self.pending_delete.take()
                {
                    self.start_delete(p.items, p.permanent);
                }
                return;
            }
            _ => {}
        }
        let Some(tree) = &self.tree else { return };
        if !action.node_ids().all(|id| tree.is_alive(id)) {
            return;
        }
        match action {
            Action::Select { col, id } => {
                self.selection.truncate(col);
                self.selection.push(id);
                self.scroll_to_focus = true;
            }
            Action::Open(id) => self.ops.open(&tree.path(id)),
            Action::Reveal(id) => self.ops.reveal(&tree.path(id)),
            Action::CopyPath(id) => {
                let text = tree.path(id).display().to_string();
                self.status = format!("Copied {text}");
                self.copy_request = Some(text);
            }
            Action::ToggleMark(id) => {
                if id != tree.root {
                    if !self.marked.remove(&id) {
                        self.marked.insert(id);
                    }
                    self.mark_times.insert(id, self.now);
                }
            }
            Action::ClearMarked => self.marked.clear(),
            Action::FocusHere(id) => {
                if tree.get(id).is_dir {
                    self.view_root = id;
                    self.selection.clear();
                    self.scroll_to_focus = true;
                }
            }
            Action::GoTo(id) => {
                if !tree.is_ancestor_or_self(self.view_root, id) || id == self.view_root {
                    self.view_root = tree.get(id).parent.unwrap_or(tree.root);
                }
                let chain = tree.ancestry(id);
                let start = chain.iter().position(|&n| n == self.view_root).unwrap() + 1;
                self.selection = chain[start..].to_vec();
                self.scroll_to_focus = true;
            }
            Action::Rescan(id) => {
                let path = tree.path(id);
                let target = if id == tree.root { None } else { Some(id) };
                if tree.get(id).is_dir {
                    self.start_scan(path, target);
                }
            }
            Action::RescanAll => {
                let path = tree.root_path.clone();
                self.start_scan(path, None);
            }
            Action::Delete(items, permanent) => self.request_delete(items, permanent),
            Action::CycleSort {
                folder,
                reveal_focus,
            } => {
                match self.sort_mode(folder).next() {
                    SortMode::Size => self.sort.remove(&folder),
                    mode => self.sort.insert(folder, mode),
                };
                self.scroll_to_focus |= reveal_focus;
            }
            _ => {}
        }
    }

    pub fn sort_mode(&self, folder: NodeId) -> SortMode {
        self.sort.get(&folder).copied().unwrap_or_default()
    }

    pub fn children(&self, folder: NodeId) -> Children<'_> {
        let tree = self.tree.as_ref().expect("children() needs a tree");
        let mode = self.sort_mode(folder);
        let ids = &tree.get(folder).children;
        if mode == SortMode::Size {
            return Children::Tree(ids);
        }
        if let Some((cached, sorted)) = self.sorted.borrow().get(&folder)
            && *cached == mode
        {
            return Children::Sorted(sorted.clone());
        }
        let sorted: Rc<[NodeId]> = sort_children(tree, ids, mode).into();
        self.sorted
            .borrow_mut()
            .insert(folder, (mode, sorted.clone()));
        Children::Sorted(sorted)
    }

    pub fn mark_progress(&self, id: NodeId) -> f32 {
        let settled = self
            .mark_times
            .get(&id)
            .map_or(1.0, |&at| ease(self.now - at, MARK_TIME));
        if self.marked.contains(&id) {
            settled
        } else {
            1.0 - settled
        }
    }

    pub fn focused(&self) -> Option<NodeId> {
        self.selection.last().copied()
    }

    pub fn target(&self) -> NodeId {
        self.focused().unwrap_or(self.view_root)
    }

    pub fn focus_col(&self) -> usize {
        self.selection.len().saturating_sub(1)
    }

    pub fn column_parent(&self, col: usize) -> NodeId {
        if col == 0 {
            self.view_root
        } else {
            self.selection[col - 1]
        }
    }

    pub fn column_parents(&self) -> Vec<NodeId> {
        let Some(tree) = &self.tree else {
            return Vec::new();
        };
        let mut parents = vec![self.view_root];
        for &s in &self.selection {
            if tree.get(s).is_dir {
                parents.push(s);
            } else {
                break;
            }
        }
        parents
    }

    pub fn marked_sorted(&self) -> Vec<NodeId> {
        let Some(tree) = &self.tree else {
            return Vec::new();
        };
        let mut marked: Vec<NodeId> = self.marked.iter().copied().collect();
        marked.sort_by_key(|&m| Reverse(tree.get(m).size));
        marked
    }

    pub fn marked_total(&self) -> u64 {
        let Some(tree) = &self.tree else { return 0 };
        self.marked
            .iter()
            .filter(|&&m| !inside_any(tree, &self.marked, m))
            .map(|&m| tree.get(m).size)
            .sum()
    }

    pub fn pending_total(&self) -> u64 {
        match (&self.pending_delete, &self.tree) {
            (Some(p), Some(tree)) => p.items.iter().map(|&i| tree.get(i).size).sum(),
            _ => 0,
        }
    }

    pub fn pending_risky(&self) -> Vec<PathBuf> {
        match (&self.pending_delete, &self.tree) {
            (Some(p), Some(tree)) => p
                .items
                .iter()
                .map(|&i| tree.path(i))
                .filter(|p| ops::is_risky(p))
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn can_confirm(&self) -> bool {
        self.pending_delete
            .as_ref()
            .is_some_and(|p| p.confirm_risky || self.pending_risky().is_empty())
    }

    pub fn result_alpha(&self) -> f32 {
        let Some(view) = &self.delete_view else {
            return 1.0;
        };
        match view.handoff_elapsed(self.now) {
            None => 0.0,
            Some(t) if t < DELETE_HANDOFF_TIME => 0.0,
            Some(t) => ease(t - DELETE_HANDOFF_TIME, DELETE_HANDOFF_TIME),
        }
    }

    pub fn progress_opacity(&self) -> Option<f32> {
        let view = self.delete_view.as_ref()?;
        if self.result_alpha() > 0.0 {
            return None;
        }
        Some(
            view.handoff_elapsed(self.now)
                .map_or(1.0, |t| 1.0 - ease(t, DELETE_HANDOFF_TIME)),
        )
    }

    pub fn keys_blocked(&self) -> bool {
        self.pending_delete.is_some()
    }

    pub fn nav(&mut self, nav: Nav) {
        if self.keys_blocked() {
            return;
        }
        if self.current_screen() == Screen::Welcome {
            let last = self.drives.len();
            self.welcome_focus = match nav {
                Nav::Home => 0,
                Nav::End => last,
                Nav::Up => self.welcome_focus.saturating_sub(1),
                Nav::Down => (self.welcome_focus + 1).min(last),
                Nav::PageUp | Nav::PageDown => self.welcome_focus,
            };
            return;
        }
        if self.tree.is_none() {
            return;
        }
        let col = self.focus_col();
        let siblings = self.children(self.column_parent(col));
        if siblings.is_empty() {
            return;
        }
        let last = siblings.len() - 1;
        let rows = self.page_rows.max(1);
        let new = match (siblings.iter().position(|&s| Some(s) == self.focused()), nav) {
            (None, _) | (Some(_), Nav::Home) => 0,
            (Some(_), Nav::End) => last,
            (Some(i), Nav::PageUp) => i.saturating_sub(rows),
            (Some(i), Nav::PageDown) => (i + rows).min(last),
            (Some(i), Nav::Up) => i.saturating_sub(1),
            (Some(i), Nav::Down) => (i + 1).min(last),
        };
        let id = siblings[new];
        self.apply(Action::Select { col, id });
    }

    pub fn enter_folder(&mut self) {
        if self.keys_blocked() || self.tree.is_none() {
            return;
        }
        if let Some(f) = self.focused()
            && let Some(&first) = self.children(f).first()
        {
            let col = self.selection.len();
            self.apply(Action::Select { col, id: first });
        }
    }

    pub fn back(&mut self) {
        if self.keys_blocked() || self.tree.is_none() {
            return;
        }
        if self.selection.len() > 1 {
            self.selection.pop();
            self.scroll_to_focus = true;
        }
    }

    pub fn up_root(&mut self) {
        if self.keys_blocked() {
            return;
        }
        if let Some(tree) = &self.tree
            && tree.get(self.view_root).parent.is_some()
        {
            self.apply(Action::GoTo(self.view_root));
        }
    }

    pub fn toggle_mark_focused(&mut self) {
        if !self.keys_blocked()
            && let Some(f) = self.focused()
        {
            self.apply(Action::ToggleMark(f));
        }
    }

    pub fn reveal_focused(&mut self) {
        if !self.keys_blocked()
            && let Some(f) = self.focused()
        {
            self.apply(Action::Reveal(f));
        }
    }

    pub fn delete_focused(&mut self, permanent: bool) {
        if !self.keys_blocked()
            && !self.busy()
            && let Some(f) = self.focused()
        {
            self.apply(Action::Delete(vec![f], permanent));
        }
    }

    pub fn cycle_sort_focused(&mut self) {
        if self.keys_blocked() || self.tree.is_none() {
            return;
        }
        let folder = self.column_parent(self.focus_col());
        self.apply(Action::CycleSort {
            folder,
            reveal_focus: true,
        });
    }

    pub fn welcome_accept(&self) -> Option<WelcomeChoice> {
        if self.current_screen() != Screen::Welcome {
            return None;
        }
        Some(match self.drives.get(self.welcome_focus) {
            Some(drive) => WelcomeChoice::Drive(drive.mount.clone()),
            None => WelcomeChoice::PickFolder,
        })
    }

    pub fn escape(&mut self) {
        if self.pending_delete.is_some() {
            self.pending_delete = None;
        } else if self.show_errors {
            self.show_errors = false;
        }
    }
}
