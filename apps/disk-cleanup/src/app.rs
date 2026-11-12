use std::cell::{Cell, RefCell};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::ops::Deref;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Color32, Frame, Key, Margin, Rect, RichText, Role, Sense, TextStyle,
    TextWrapMode, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::ops::{self, DriveInfo, FileOps, SystemOps, format_count, format_size};
use crate::scanner::{self, Progress, ScanNode};
use crate::theme::{self, icons};
use crate::tree::{NodeId, Tree};
use ui_kit::chrome::{self, TITLE_HEIGHT};
use ui_kit::inspect;
use ui_kit::motion::{self, Presence, Timing, ease};
use ui_kit::widgets::{self, strong_text};

const COL_WIDTH: f32 = 304.0;
const ROW_HEIGHT: f32 = 26.0;
const HEADER_HEIGHT: f32 = 34.0;
const UNIT_SLOT: f32 = 24.0;
const KEYS_HEIGHT: f32 = 144.0;

struct ScanJob {
    path: PathBuf,
    /// `Some` when rescanning a subtree of the current tree.
    target: Option<NodeId>,
    progress: Arc<Progress>,
    rx: Receiver<ScanNode>,
    started: Instant,
}

struct DeleteJob {
    rx: Receiver<(NodeId, PathBuf, Result<(), String>)>,
    sizes: HashMap<NodeId, u64>,
    progress: DeleteProgress,
    permanent: bool,
    removed: usize,
}

#[derive(Clone, Copy)]
struct DeleteProgress {
    total: usize,
    done: usize,
    total_bytes: u64,
    deleted_bytes: u64,
}

impl DeleteProgress {
    fn fraction(&self) -> f64 {
        if self.total_bytes > 0 {
            self.deleted_bytes as f64 / self.total_bytes as f64
        } else {
            self.done as f64 / self.total.max(1) as f64
        }
    }
}

struct DeleteView {
    progress: DeleteProgress,
    fraction: motion::Tween,
    ended: Option<f64>,
}

impl DeleteView {
    fn handoff_elapsed(&self, now: f64) -> Option<f64> {
        let ended = self.ended?;
        Some(now - ended.max(self.fraction.settles_at())).filter(|t| *t >= 0.0)
    }
}

struct PendingDelete {
    items: Vec<NodeId>,
    permanent: bool,
    confirm_risky: bool,
}

const COLUMN_TIMING: Timing = Timing {
    open: 0.20,
    close: 0.13,
};
const MARK_TIME: f64 = 0.18;
const SCREEN_TIME: f64 = 0.24;
const FOCUS_TIME: f32 = 0.12;
const DELETE_PROGRESS_TIME: f64 = 0.40;
const DELETE_HANDOFF_TIME: f64 = 0.12;
const DELETE_BAR_WIDTH: f32 = 160.0;
const DRIVE_ARROW_SLOT: f32 = 44.0;

enum Action {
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
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum SortMode {
    #[default]
    Size,
    Name,
    Modified,
}

impl SortMode {
    fn next(self) -> Self {
        match self {
            Self::Size => Self::Name,
            Self::Name => Self::Modified,
            Self::Modified => Self::Size,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Size => "Size ↓",
            Self::Name => "Name",
            Self::Modified => "Modified ↓",
        }
    }

    fn describe(self) -> &'static str {
        match self {
            Self::Size => "size, largest first",
            Self::Name => "name, A to Z",
            Self::Modified => "date modified, newest first",
        }
    }
}

type SortedChildren = HashMap<NodeId, (SortMode, Rc<[NodeId]>)>;

enum Children<'t> {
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

pub struct DiskApp {
    ops: Arc<dyn FileOps>,
    drives: Vec<DriveInfo>,
    tree: Option<Tree>,
    view_root: NodeId,
    /// `selection[i]` is the selected entry in column `i`; the last one has keyboard focus.
    selection: Vec<NodeId>,
    marked: HashSet<NodeId>,
    sort: HashMap<NodeId, SortMode>,
    // PERF: re-sorting a 100k-entry folder every frame is too slow; cleared whenever the tree changes.
    sorted: RefCell<SortedChildren>,
    scan: Option<ScanJob>,
    delete: Option<DeleteJob>,
    delete_view: Option<DeleteView>,
    pending_delete: Option<PendingDelete>,
    scan_cancelled: bool,
    scan_duration: Option<Duration>,
    freed: u64,
    errors: Vec<String>,
    show_errors: bool,
    status: String,
    scroll_to_focus: bool,
    page_rows: Cell<usize>,
    copy_request: Option<String>,
    now: f64,
    columns: Vec<Presence<NodeId>>,
    mark_times: HashMap<NodeId, f64>,
    screen: (u8, f64),
    welcome_focus: usize,
}

impl DiskApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial: Option<PathBuf>) -> Self {
        let mut app = Self::build(cc, ops::list_drives(), Arc::new(SystemOps));
        if let Some(path) = initial {
            app.start_scan(path, None);
        }
        app
    }

    pub fn with_tree(cc: &eframe::CreationContext<'_>, tree: Tree, ops: Arc<dyn FileOps>) -> Self {
        let mut app = Self::build(cc, Vec::new(), ops);
        app.view_root = tree.root;
        app.tree = Some(tree);
        app
    }

    fn build(
        cc: &eframe::CreationContext<'_>,
        drives: Vec<DriveInfo>,
        ops: Arc<dyn FileOps>,
    ) -> Self {
        theme::install(&cc.egui_ctx);
        inspect::install(&cc.egui_ctx);
        Self {
            ops,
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
            page_rows: Cell::new(1),
            copy_request: None,
            now: 0.0,
            columns: Vec::new(),
            mark_times: HashMap::new(),
            screen: (u8::MAX, 0.0),
            welcome_focus: 0,
        }
    }

    // ---------------------------------------------------------------- jobs

    fn busy(&self) -> bool {
        self.scan.is_some() || self.delete.is_some()
    }

    fn start_scan(&mut self, path: PathBuf, target: Option<NodeId>) {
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

    fn poll_jobs(&mut self) {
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
                        if cancelled {
                            " (cancelled, partial)"
                        } else {
                            ""
                        },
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
                            if permanent {
                                "Deleted"
                            } else {
                                "Moved to Recycle Bin:"
                            },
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

    /// Drop references to nodes that no longer exist.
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
        // If a folder is deleted, its contents don't need to be listed separately.
        let set: HashSet<NodeId> = items.iter().copied().collect();
        items.retain(|&i| {
            let mut cur = tree.get(i).parent;
            while let Some(p) = cur {
                if set.contains(&p) {
                    return false;
                }
                cur = tree.get(p).parent;
            }
            true
        });
        items.sort_by_key(|&i| std::cmp::Reverse(tree.get(i).size));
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
        std::thread::spawn(move || {
            for (id, path) in jobs {
                let r = ops.delete(&path, permanent);
                if tx.send((id, path, r)).is_err() {
                    break;
                }
            }
        });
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
            fraction: motion::Tween::new(0.0, DELETE_PROGRESS_TIME),
            ended: None,
        });
    }

    // ------------------------------------------------------------- actions

    fn apply(&mut self, action: Action) {
        let Some(tree) = &self.tree else { return };
        match action {
            Action::Select { col, id } => {
                self.selection.truncate(col);
                self.selection.push(id);
                self.scroll_to_focus = true;
            }
            Action::Open(id) => self.ops.open(&tree.path(id)),
            Action::Reveal(id) => self.ops.reveal(&tree.path(id)),
            Action::CopyPath(id) => {
                let ctx_text = tree.path(id).display().to_string();
                self.status = format!("Copied {ctx_text}");
                self.copy_request = Some(ctx_text);
            }
            Action::ToggleMark(id) => {
                if id != tree.root {
                    if !self.marked.remove(&id) {
                        self.marked.insert(id);
                    }
                    self.mark_times.insert(id, self.now);
                }
            }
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
        }
    }

    fn sort_mode(&self, folder: NodeId) -> SortMode {
        self.sort.get(&folder).copied().unwrap_or_default()
    }

    fn children<'t>(&self, tree: &'t Tree, folder: NodeId) -> Children<'t> {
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

    fn mark_progress(&self, id: NodeId) -> f32 {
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

    fn focused(&self) -> Option<NodeId> {
        self.selection.last().copied()
    }

    fn column_parent(&self, col: usize) -> NodeId {
        if col == 0 {
            self.view_root
        } else {
            self.selection[col - 1]
        }
    }

    fn welcome_keys(&mut self, ctx: &egui::Context) {
        if ctx.memory(|memory| memory.focused().is_some()) {
            return;
        }
        let folder_button = self.drives.len();
        let (up, down, home, end, accept) = ctx.input(|i| {
            (
                i.key_pressed(Key::ArrowUp),
                i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::Home),
                i.key_pressed(Key::End),
                i.modifiers.is_none()
                    && (i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::Enter)),
            )
        });
        if home {
            self.welcome_focus = 0;
        } else if end {
            self.welcome_focus = folder_button;
        } else if up {
            self.welcome_focus = self.welcome_focus.saturating_sub(1);
        } else if down {
            self.welcome_focus = (self.welcome_focus + 1).min(folder_button);
        }
        if accept {
            let path = match self.drives.get(self.welcome_focus) {
                Some(drive) => Some(drive.mount.clone()),
                None => rfd::FileDialog::new().pick_folder(),
            };
            if let Some(path) = path {
                self.start_scan(path, None);
            }
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        if self.pending_delete.is_some() || ctx.egui_wants_keyboard_input() {
            return;
        }
        if self.tree.is_none() && self.scan.is_none() {
            self.welcome_keys(ctx);
            return;
        }
        let Some(tree) = &self.tree else { return };
        let (up, down, left, right, space, del, shift, enter, back, mut home, mut end) =
            ctx.input(|i| {
                (
                    i.key_pressed(Key::ArrowUp),
                    i.key_pressed(Key::ArrowDown),
                    i.key_pressed(Key::ArrowLeft),
                    i.key_pressed(Key::ArrowRight),
                    i.key_pressed(Key::Space),
                    i.key_pressed(Key::Delete),
                    i.modifiers.shift,
                    i.key_pressed(Key::Enter),
                    i.key_pressed(Key::Backspace),
                    i.key_pressed(Key::Home),
                    i.key_pressed(Key::End),
                )
            });

        let (page_up, page_down, command, cycle_sort) = ctx.input(|i| {
            (
                i.key_pressed(Key::PageUp),
                i.key_pressed(Key::PageDown),
                i.modifiers.command,
                i.modifiers.matches_exact(egui::Modifiers::COMMAND) && i.key_pressed(Key::S),
            )
        });
        home |= page_up && command;
        end |= page_down && command;
        let page = (page_up || page_down) && !command;

        let col = self.selection.len().saturating_sub(1);
        let siblings = self.children(tree, self.column_parent(col));
        let idx = self
            .focused()
            .and_then(|f| siblings.iter().position(|&s| s == f));
        let mut actions = Vec::new();

        if (up || down || home || end || page) && !siblings.is_empty() {
            let rows = self.page_rows.get();
            let new = match idx {
                None => 0,
                Some(_) if home => 0,
                Some(_) if end => siblings.len() - 1,
                Some(i) if page_up => i.saturating_sub(rows),
                Some(i) if page_down => (i + rows).min(siblings.len() - 1),
                Some(i) if up => i.saturating_sub(1),
                Some(i) => (i + 1).min(siblings.len() - 1),
            };
            actions.push(Action::Select {
                col,
                id: siblings[new],
            });
        }
        if right
            && let Some(f) = self.focused()
            && let Some(&first) = self.children(tree, f).first()
        {
            actions.push(Action::Select {
                col: self.selection.len(),
                id: first,
            });
        }
        if cycle_sort {
            actions.push(Action::CycleSort {
                folder: self.column_parent(col),
                reveal_focus: true,
            });
        }
        if left && self.selection.len() > 1 {
            self.selection.pop();
            self.scroll_to_focus = true;
        }
        if back && tree.get(self.view_root).parent.is_some() {
            actions.push(Action::GoTo(self.view_root));
        }
        if let Some(f) = self.focused() {
            if space {
                actions.push(Action::ToggleMark(f));
            }
            if enter {
                actions.push(Action::Reveal(f));
            }
            if del && !self.busy() {
                actions.push(Action::Delete(vec![f], shift));
            }
        }
        for a in actions {
            self.apply(a);
        }
    }
}

// ------------------------------------------------------------------ UI

impl eframe::App for DiskApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.now = ctx.input(|i| i.time);
        let now = self.now;
        self.poll_jobs();
        if self.busy() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        if let Some(text) = self.copy_request.take() {
            ctx.copy_text(text);
        }
        self.mark_times.retain(|_, at| now - *at < MARK_TIME);
        let screen = match (&self.tree, &self.scan) {
            (Some(_), _) => 2,
            (None, Some(_)) => 1,
            (None, None) => 0,
        };
        if self.screen.0 != screen {
            self.screen = (screen, now);
            self.columns.clear();
        }
        let fade = ease(now - self.screen.1, SCREEN_TIME);
        if fade < 1.0 || !self.mark_times.is_empty() {
            ctx.request_repaint();
        }
        self.handle_keys(&ctx);

        let mut actions = Vec::new();

        let chrome = Frame::new().fill(theme::PANEL);
        egui::Panel::top("titlebar")
            .frame(chrome)
            .exact_size(TITLE_HEIGHT)
            .show(ui, |ui| {
                self.title_bar_ui(ui, &mut actions);
            });
        egui::Panel::bottom("status")
            .frame(chrome.inner_margin(Margin::symmetric(14, 5)))
            .show(ui, |ui| {
                self.status_ui(ui);
            });
        if self.tree.is_some() {
            egui::Panel::right("inspector")
                .frame(chrome.inner_margin(Margin::same(18)))
                .default_size(340.0)
                .min_size(290.0)
                .show(ui, |ui| {
                    ui.set_opacity(fade);
                    self.inspector_ui(ui, &mut actions);
                });
        }
        let canvas = Frame::new().fill(theme::CANVAS);
        egui::CentralPanel::default().frame(canvas).show(ui, |ui| {
            ui.set_opacity(fade);
            if self.tree.is_some() {
                self.columns_ui(ui, &mut actions);
            } else if let Some(job) = &self.scan {
                scan_progress_ui(ui, job);
            } else {
                self.welcome_ui(ui);
            }
        });

        for a in actions {
            self.apply(a);
        }
        self.confirm_delete_ui(&ctx);
        self.errors_ui(&ctx);
        chrome::window_edges(&ctx);
    }
}

impl DiskApp {
    fn title_bar_ui(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        chrome::title_bar(ui, |ui| self.toolbar_ui(ui, actions));
    }

    fn toolbar_ui(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let Some(tree) = &self.tree else {
            ui.horizontal_centered(|ui| ui.label(strong_text("Disk Cleanup", 13.5)));
            return;
        };
        let busy = self.busy();
        let target = self.focused().unwrap_or(self.view_root);
        let mut scan_path = None;

        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.spacing_mut().button_padding = vec2(5.0, 5.0);
                for (i, id) in tree.ancestry(target).into_iter().enumerate() {
                    if i > 0 {
                        ui.label(RichText::new("\\").color(theme::LINE_STRONG));
                    }
                    let name = if i == 0 {
                        let root = tree.root_path.display().to_string();
                        root.trim_end_matches('\\').to_owned()
                    } else {
                        tree.get(id).name.clone()
                    };
                    let text = if id == self.view_root {
                        strong_text(name, 13.5)
                    } else if id == target {
                        RichText::new(name).color(theme::TEXT)
                    } else {
                        RichText::new(name).color(theme::TEXT_DIM)
                    };
                    if ui
                        .add(egui::Button::new(text).frame(false))
                        .on_hover_text("Show this folder")
                        .clicked()
                    {
                        actions.push(Action::GoTo(id));
                    }
                }
            },
            |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    ui.menu_button("Scan another…", |ui| {
                        for d in &self.drives {
                            let free = format!("{} free", format_size(d.available));
                            let label = d.mount.display().to_string();
                            if ui
                                .add(egui::Button::new(label).shortcut_text(free))
                                .clicked()
                            {
                                scan_path = Some(d.mount.clone());
                                ui.close();
                            }
                        }
                        ui.separator();
                        if ui.button("Choose a folder…").clicked() {
                            scan_path = rfd::FileDialog::new().pick_folder();
                            ui.close();
                        }
                    });
                    if ui
                        .button("Rescan")
                        .on_hover_text("Scan the whole tree again")
                        .clicked()
                    {
                        scan_path = Some(tree.root_path.clone());
                    }
                });
            },
        );
        if let Some(p) = scan_path {
            self.start_scan(p, None);
        }
    }

    fn status_ui(&mut self, ui: &mut Ui) {
        let now = self.now;
        let handoff = self.delete_view.as_ref().map(|v| v.handoff_elapsed(now));
        let result_alpha = match handoff {
            None => 1.0,
            Some(None) => 0.0,
            Some(Some(t)) if t < DELETE_HANDOFF_TIME => 0.0,
            Some(Some(t)) => ease(t - DELETE_HANDOFF_TIME, DELETE_HANDOFF_TIME),
        };
        if let Some(Some(t)) = handoff
            && t >= 2.0 * DELETE_HANDOFF_TIME
        {
            self.delete_view = None;
        } else if let Some(view) = &self.delete_view
            && (view.fraction.moving(now) || view.ended.is_some())
        {
            ui.ctx().request_repaint();
        }
        ui.horizontal(|ui| {
            if self.scan.is_some() && self.tree.is_none() {
            } else if let Some(job) = &self.scan {
                ui.add(egui::Spinner::new().size(14.0));
                let p = &job.progress;
                ui.label(format!(
                    "Scanning… {} files, {}",
                    format_count(p.files.load(Ordering::Relaxed)),
                    format_size(p.bytes.load(Ordering::Relaxed))
                ));
                if ui.button("Cancel").clicked() {
                    p.cancel.store(true, Ordering::Relaxed);
                }
            } else if let Some(view) = &self.delete_view
                && result_alpha == 0.0
            {
                let fade = view
                    .handoff_elapsed(now)
                    .map_or(1.0, |t| 1.0 - ease(t, DELETE_HANDOFF_TIME));
                delete_progress_ui(ui, view, now, fade);
            } else {
                let dim = theme::TEXT_DIM.gamma_multiply(result_alpha);
                ui.label(RichText::new(&self.status).color(dim));
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                if !self.errors.is_empty() {
                    let n = self.errors.len();
                    let label = format!("{n} error{}", if n == 1 { "" } else { "s" });
                    let text = RichText::new(label).color(theme::REMOVE);
                    if ui.add(egui::Button::new(text).frame(false)).clicked() {
                        self.show_errors = true;
                    }
                }
                if let Some(tree) = &self.tree {
                    let root = tree.get(tree.root);
                    ui.label(
                        RichText::new(format!(
                            "{} in {} files, {} folders{}",
                            format_size(root.size),
                            format_count(root.files),
                            format_count(root.dirs),
                            if self.scan_cancelled {
                                " (partial)"
                            } else {
                                ""
                            }
                        ))
                        .color(theme::TEXT_DIM),
                    );
                }
                if self.freed > 0 && result_alpha > 0.0 {
                    ui.label(
                        RichText::new(format!("Freed {}", format_size(self.freed)))
                            .color(theme::FREED.gamma_multiply(result_alpha)),
                    );
                }
            });
        });
    }

    fn welcome_ui(&mut self, ui: &mut Ui) {
        let mut scan_path = None;
        let mut focus = self.welcome_focus;
        let width = 560.0f32.min(ui.available_width() - 48.0);
        let left = ui.max_rect().center().x - width / 2.0;
        let top = ui.max_rect().top() + (ui.available_height() * 0.14).max(24.0);
        let area = Rect::from_min_size(pos2(left, top), vec2(width, ui.available_height()));
        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
            ui.label(strong_text("Choose a drive to scan", 28.0));
            ui.label(
                RichText::new(
                    "Scanning only reads the disk. Nothing is removed until you confirm it.",
                )
                .color(theme::TEXT_DIM),
            );
            ui.add_space(22.0);
            ui.spacing_mut().item_spacing.y = 8.0;
            let pointer_moved = ui.input(|i| i.pointer.is_moving());
            for (index, d) in self.drives.iter().enumerate() {
                let resp = drive_row(ui, d, focus == index);
                if resp.has_focus() || (resp.hovered() && pointer_moved) {
                    focus = index;
                }
                if resp.clicked() {
                    scan_path = Some(d.mount.clone());
                }
            }
            ui.add_space(10.0);
            let folder_button = self.drives.len();
            let resp = ui.button("Choose a folder…");
            if resp.has_focus() || (resp.hovered() && pointer_moved) {
                focus = folder_button;
            }
            if focus == folder_button {
                theme::outline(ui.painter(), resp.rect, 5.0, theme::LINE_STRONG);
                enter_arrow(
                    ui.painter(),
                    pos2(resp.rect.right() + 16.0, resp.rect.center().y),
                    theme::TEXT_STRONG,
                );
            }
            if resp.clicked() {
                scan_path = rfd::FileDialog::new().pick_folder();
            }
        });
        self.welcome_focus = focus;
        if let Some(p) = scan_path {
            self.start_scan(p, None);
        }
    }

    fn columns_ui(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let tree = self.tree.as_ref().unwrap();
        // Parent node of each visible column.
        let mut parents = vec![self.view_root];
        for &s in &self.selection {
            if tree.get(s).is_dir {
                parents.push(s);
            } else {
                break;
            }
        }
        let focus_col = self.selection.len().saturating_sub(1);
        let scroll_to_focus = std::mem::take(&mut self.scroll_to_focus);
        let now = self.now;
        motion::sync(&mut self.columns, &parents, now, &COLUMN_TIMING, |parent| {
            tree.is_alive(parent)
        });
        if self.columns.iter().any(|c| c.moving(now, &COLUMN_TIMING)) {
            ui.ctx().request_repaint();
        }
        let columns = self.columns.clone();

        egui::ScrollArea::horizontal()
            .id_salt("columns")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let height = ui.available_height();
                    let mut focus_rect: Option<Rect> = None;
                    let mut ignored = Vec::new();
                    for (col, motion) in columns.iter().enumerate() {
                        let live = motion.live();
                        let shown = motion.shown(now, &COLUMN_TIMING);
                        let sliding = motion.slides || !live;
                        let reveal = if sliding {
                            COL_WIDTH * shown
                        } else {
                            COL_WIDTH
                        };
                        let reserved = if live { COL_WIDTH } else { reveal };
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(reserved, height), Sense::hover());
                        let visible = Rect::from_min_size(rect.min, vec2(reveal, height));
                        let content = Rect::from_min_max(
                            pos2(visible.right() - COL_WIDTH, visible.top()),
                            visible.max,
                        );
                        let mut col_ui = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(content)
                                .layout(egui::Layout::top_down(Align::Min))
                                .id_salt(("col", col, motion.key)),
                        );
                        col_ui.set_clip_rect(visible.intersect(ui.clip_rect()));
                        col_ui.set_opacity(if sliding { shown } else { 0.4 + 0.6 * shown });
                        self.column_ui(
                            &mut col_ui,
                            tree,
                            col,
                            motion.key,
                            live && col == focus_col,
                            live && scroll_to_focus,
                            motion.opening(now, &COLUMN_TIMING),
                            if live { &mut *actions } else { &mut ignored },
                        );
                        ui.painter().vline(
                            visible.right(),
                            rect.y_range(),
                            ui.visuals().widgets.noninteractive.bg_stroke,
                        );
                        if live && (col == focus_col || col == focus_col + 1) {
                            focus_rect = Some(focus_rect.map_or(rect, |r| r.union(rect)));
                        }
                    }
                    if scroll_to_focus && let Some(r) = focus_rect {
                        ui.scroll_to_rect(r, None);
                    }
                });
            });
    }

    #[allow(clippy::too_many_arguments)]
    fn column_ui(
        &self,
        ui: &mut Ui,
        tree: &Tree,
        col: usize,
        parent: NodeId,
        focused: bool,
        scroll_to_focus: bool,
        grow: f32,
        actions: &mut Vec<Action>,
    ) {
        let pnode = tree.get(parent);
        let children = self.children(tree, parent);
        let selected = self.selection.get(col).copied();
        let mode = self.sort_mode(parent);

        let (hrect, header) =
            ui.allocate_exact_size(vec2(COL_WIDTH, HEADER_HEIGHT), Sense::click());
        let painter = ui.painter_at(hrect);
        let header_fill = if header.hovered() {
            theme::RAISED
        } else {
            theme::PANEL
        };
        painter.rect_filled(hrect, 0.0, header_fill);
        painter.hline(
            hrect.x_range(),
            hrect.bottom() - 0.5,
            egui::Stroke::new(1.0, theme::LINE),
        );
        let title = if pnode.parent.is_none() {
            tree.root_path.display().to_string()
        } else {
            pnode.name.clone()
        };
        let size_w = paint_size(
            &painter,
            pos2(hrect.right() - 14.0, hrect.center().y),
            &format_size(pnode.size),
            Some(theme::TEXT_DIM),
        );
        let mode_rect = painter.text(
            pos2(hrect.right() - 14.0 - size_w - 10.0, hrect.center().y),
            Align2::RIGHT_CENTER,
            mode.label(),
            theme::body(11.5),
            theme::TEXT_DIM,
        );
        inspect::mark(ui, "sort mode", mode_rect);
        header.widget_info(|| {
            WidgetInfo::labeled(
                Role::Button,
                true,
                format!("{title}, sorted by {}", mode.describe()),
            )
        });
        let title_galley = WidgetText::from(strong_text(title, 13.5)).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            COL_WIDTH - size_w - mode_rect.width() - 50.0,
            TextStyle::Body,
        );
        painter.galley(
            pos2(
                hrect.left() + 14.0,
                hrect.center().y - title_galley.size().y / 2.0,
            ),
            title_galley,
            theme::TEXT_STRONG,
        );
        let header = header
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(format!(
                "Sorted by {}. Click to sort by {}.",
                mode.describe(),
                mode.next().describe()
            ));
        if header.clicked() {
            actions.push(Action::CycleSort {
                folder: parent,
                reveal_focus: false,
            });
        }

        if children.is_empty() {
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.add_space(14.0);
                ui.label(
                    RichText::new(if pnode.error {
                        "This folder could not be read."
                    } else {
                        "This folder is empty."
                    })
                    .color(theme::TEXT_DIM),
                );
            });
            return;
        }

        let focus_index = selected.and_then(|s| children.iter().position(|&c| c == s));
        egui::ScrollArea::vertical()
            .id_salt(("rows", col, parent))
            .auto_shrink([false, false])
            .show_viewport(ui, |ui, viewport| {
                let n = children.len();
                if focused {
                    self.page_rows
                        .set(((viewport.height() / ROW_HEIGHT) as usize).max(1));
                }
                let width = ui.available_width();
                ui.set_min_height(n as f32 * ROW_HEIGHT);
                let origin = ui.min_rect().min;
                let first = (viewport.min.y / ROW_HEIGHT).floor().max(0.0) as usize;
                let last = ((viewport.max.y / ROW_HEIGHT).ceil() as usize + 1).min(n);
                let highlight = focus_index.map(|i| {
                    let y = ui.ctx().animate_value_with_time(
                        ui.scope_id().with("highlight"),
                        i as f32 * ROW_HEIGHT,
                        0.08,
                    );
                    Rect::from_min_size(origin + vec2(0.0, y), vec2(width, ROW_HEIGHT))
                        .shrink2(vec2(6.0, 1.0))
                });
                if let Some(rect) = highlight {
                    let fill = if focused {
                        theme::SELECT
                    } else {
                        theme::RAISED
                    };
                    ui.painter().rect_filled(rect, 4.0, fill);
                }
                for i in first..last {
                    let id = children[i];
                    let rect = Rect::from_min_size(
                        origin + vec2(0.0, i as f32 * ROW_HEIGHT),
                        vec2(width, ROW_HEIGHT),
                    );
                    self.row_ui(
                        ui,
                        tree,
                        rect,
                        id,
                        col,
                        pnode.size,
                        selected == Some(id),
                        focused,
                        grow,
                        actions,
                    );
                }
                if focused && let Some(rect) = highlight {
                    theme::outline(ui.painter(), rect, 4.0, theme::LINE_STRONG);
                }
                if scroll_to_focus && let Some(i) = focus_index {
                    let rect = Rect::from_min_size(
                        origin + vec2(0.0, i as f32 * ROW_HEIGHT),
                        vec2(width, ROW_HEIGHT),
                    );
                    ui.scroll_to_rect(rect, None);
                }
            });
    }

    #[allow(clippy::too_many_arguments)]
    fn row_ui(
        &self,
        ui: &mut Ui,
        tree: &Tree,
        rect: Rect,
        id: NodeId,
        col: usize,
        parent_size: u64,
        selected: bool,
        focused_col: bool,
        grow: f32,
        actions: &mut Vec<Action>,
    ) {
        let node = tree.get(id);
        let resp = ui.interact(rect, ui.scope_id().with(("row", id)), Sense::click());
        let painter = ui.painter_at(rect);
        let marked = self.marked.contains(&id);
        resp.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, marked, &node.name));
        ui.ctx()
            .accesskit_node_builder(resp.id, |row| row.set_selected(selected));
        let inner = rect.shrink2(vec2(6.0, 1.0));
        let cursor = selected && focused_col;

        if !selected && resp.hovered() {
            painter.rect_filled(inner, 4.0, theme::PANEL);
        }

        let frac = if parent_size > 0 {
            node.size as f32 / parent_size as f32
        } else {
            0.0
        };
        if frac > 0.0 {
            let mark = self.mark_progress(id);
            let rest = if cursor { 0.36 } else { 0.20 };
            let hue = theme::MASS.lerp_to_gamma(theme::REMOVE, mark);
            let strength = rest + (0.32 - rest) * mark;
            let bar = Rect::from_min_size(
                inner.min,
                vec2((inner.width() * frac * grow).max(2.0), inner.height()),
            );
            painter.rect_filled(bar, 4.0, theme::tint(hue, strength));
        }

        let text_color = if cursor {
            theme::TEXT_STRONG
        } else if marked {
            theme::REMOVE_TEXT
        } else {
            theme::TEXT
        };
        let cy = inner.center().y;

        let icon_center = pos2(inner.left() + 15.0, cy);
        if marked {
            icons::check_badge(&painter, icon_center, theme::REMOVE);
        } else if node.is_dir {
            icons::folder(&painter, icon_center);
        } else {
            icons::file(&painter, icon_center);
        }

        if node.is_dir {
            let color = if cursor {
                theme::TEXT_STRONG
            } else {
                theme::LINE_STRONG
            };
            icons::chevron(&painter, pos2(inner.right() - 9.0, cy), color);
        }
        let right = inner.right() - 20.0;
        let sw = paint_size(
            &painter,
            pos2(right, cy),
            &format_size(node.size),
            cursor.then_some(theme::TEXT_STRONG),
        );

        let name_left = inner.left() + 30.0;
        let mut name = node.name.clone();
        if node.error {
            name.push_str("  ⚠");
        }
        let name_galley = WidgetText::from(name).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            (right - sw - 10.0 - name_left).max(10.0),
            TextStyle::Body,
        );
        let name_rect = Rect::from_min_size(
            pos2(name_left, cy - name_galley.size().y / 2.0),
            name_galley.size(),
        );
        inspect::mark(ui, "row name", name_rect);
        inspect::mark(
            ui,
            "row size",
            Rect::from_min_max(
                pos2(right - sw, name_rect.top()),
                pos2(right, name_rect.bottom()),
            ),
        );
        painter.galley(name_rect.min, name_galley, text_color);

        if resp.clicked() {
            actions.push(Action::Select { col, id });
        }
        if resp.double_clicked() {
            if node.is_dir {
                actions.push(Action::FocusHere(id));
            } else {
                actions.push(Action::Open(id));
            }
        }
        let resp = resp.on_hover_text(format!(
            "{}\n{} ({:.1}% of folder)",
            node.name,
            format_size(node.size),
            frac * 100.0
        ));
        resp.context_menu(|ui| {
            actions.push(Action::Select { col, id });
            self.item_menu(ui, tree, id, actions);
        });
    }

    fn item_menu(&self, ui: &mut Ui, tree: &Tree, id: NodeId, actions: &mut Vec<Action>) {
        let node = tree.get(id);
        let busy = self.busy();
        if ui.button("Open").clicked() {
            actions.push(Action::Open(id));
            ui.close();
        }
        if ui.button("Show in Explorer").clicked() {
            actions.push(Action::Reveal(id));
            ui.close();
        }
        if ui.button("Copy path").clicked() {
            actions.push(Action::CopyPath(id));
            ui.close();
        }
        if node.is_dir {
            if ui.button("Show as root column").clicked() {
                actions.push(Action::FocusHere(id));
                ui.close();
            }
            if ui
                .add_enabled(!busy, egui::Button::new("Rescan folder"))
                .clicked()
            {
                actions.push(Action::Rescan(id));
                ui.close();
            }
        }
        ui.separator();
        let mark = if self.marked.contains(&id) {
            "Unmark"
        } else {
            "Mark for removal"
        };
        if ui.button(mark).clicked() {
            actions.push(Action::ToggleMark(id));
            ui.close();
        }
        if ui
            .add_enabled(!busy, egui::Button::new("Move to Recycle Bin…"))
            .clicked()
        {
            actions.push(Action::Delete(vec![id], false));
            ui.close();
        }
        if ui
            .add_enabled(
                !busy,
                egui::Button::new(RichText::new("Delete permanently…").color(theme::REMOVE)),
            )
            .clicked()
        {
            actions.push(Action::Delete(vec![id], true));
            ui.close();
        }
    }

    fn inspector_ui(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        egui::ScrollArea::vertical()
            .id_salt("inspector")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.inspector_body(ui, actions);
                let room = ui.available_height() - KEYS_HEIGHT;
                if room > 0.0 {
                    ui.add_space(room);
                }
                keys_legend(ui);
            });
    }

    fn inspector_body(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let tree = self.tree.as_ref().unwrap();
        let id = self.focused().unwrap_or(self.view_root);
        let node = tree.get(id);
        let busy = self.busy();
        let path = tree.path(id);

        let is_marked = self.marked.contains(&id);
        let name = if node.parent.is_none() {
            path.display().to_string()
        } else {
            node.name.clone()
        };
        ui.add(egui::Label::new(strong_text(name, 20.0)).wrap());
        ui.add(
            egui::Label::new(
                RichText::new(path.display().to_string())
                    .small()
                    .color(theme::TEXT_DIM),
            )
            .wrap(),
        );
        ui.add_space(12.0);

        big_size(ui, &format_size(node.size), 40.0, 18.0);
        ui.label(
            RichText::new(format!("{} bytes", format_count(node.size)))
                .small()
                .color(theme::TEXT_DIM),
        );

        if let Some(p) = node.parent {
            ui.add_space(12.0);
            let hue = if is_marked {
                theme::REMOVE
            } else {
                theme::MASS
            };
            let parent = tree.get(p);
            let parent_name = if parent.parent.is_none() {
                tree.root_path.display().to_string()
            } else {
                parent.name.clone()
            };
            let of_parent = format!("of {parent_name}");
            share_row(ui, "parent", &of_parent, node.size, parent.size, hue);
            if p != tree.root {
                let total = tree.get(tree.root).size;
                share_row(ui, "scan", "of everything scanned", node.size, total, hue);
            }
        }

        ui.add_space(6.0);
        let grid = egui::Grid::new("info")
            .num_columns(2)
            .min_row_height(18.0)
            .spacing([18.0, 4.0]);
        grid.show(ui, |ui| {
            let fact = |ui: &mut Ui, key: &str, value: String| {
                ui.label(RichText::new(key).color(theme::TEXT_DIM));
                ui.label(value);
                ui.end_row();
            };
            if node.is_dir {
                fact(ui, "Files", format_count(node.files));
                fact(ui, "Folders", format_count(node.dirs));
            }
            if let Some(m) = node.modified {
                let dt: chrono::DateTime<chrono::Local> = m.into();
                fact(ui, "Modified", dt.format("%Y-%m-%d %H:%M").to_string());
            }
        });
        if node.error {
            ui.label(
                RichText::new("Part of this folder could not be read, so it may be larger.")
                    .color(theme::REMOVE_TEXT),
            );
        }

        ui.add_space(12.0);
        let wide = vec2(ui.available_width(), 32.0);
        if node.parent.is_some() {
            let mark = if is_marked {
                "Unmark"
            } else {
                "Mark for removal"
            };
            let mark = egui::Button::new(mark).shortcut_text("Space");
            if ui.add(mark.min_size(wide)).clicked() {
                actions.push(Action::ToggleMark(id));
            }
            let bin = egui::Button::new("Move to Recycle Bin…").shortcut_text("Del");
            if ui.add_enabled(!busy, bin.min_size(wide)).clicked() {
                actions.push(Action::Delete(vec![id], false));
            }
        }
        ui.horizontal_wrapped(|ui| {
            let quiet = |text: &str| {
                egui::Button::new(RichText::new(text).color(theme::TEXT_DIM)).frame(false)
            };
            if ui.add(quiet("Open")).clicked() {
                actions.push(Action::Open(id));
            }
            if ui.add(quiet("Show in Explorer")).clicked() {
                actions.push(Action::Reveal(id));
            }
            if node.is_dir && ui.add_enabled(!busy, quiet("Rescan")).clicked() {
                actions.push(Action::Rescan(id));
            }
        });

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        let mut marked: Vec<NodeId> = self.marked.iter().copied().collect();
        marked.sort_by_key(|&m| std::cmp::Reverse(tree.get(m).size));
        let total: u64 = {
            // Don't double count items nested inside other marked items.
            marked
                .iter()
                .filter(|&&m| {
                    let mut cur = tree.get(m).parent;
                    while let Some(p) = cur {
                        if self.marked.contains(&p) {
                            return false;
                        }
                        cur = tree.get(p).parent;
                    }
                    true
                })
                .map(|&m| tree.get(m).size)
                .sum()
        };
        egui::Sides::new().show(
            ui,
            |ui| {
                ui.label(strong_text("Marked for removal", 14.5));
            },
            |ui| {
                if !marked.is_empty() {
                    ui.label(
                        RichText::new(format_size(total))
                            .font(theme::strong(14.5))
                            .color(theme::REMOVE),
                    );
                }
            },
        );
        if marked.is_empty() {
            ui.label(
                RichText::new(
                    "Nothing marked yet. Press Space on an item to collect it here, \
                     then remove everything in one go.",
                )
                .color(theme::TEXT_DIM),
            );
            return;
        }

        let mut clear = false;
        ui.horizontal(|ui| {
            let n = marked.len();
            let label = format!(
                "Move {n} item{} to Recycle Bin…",
                if n == 1 { "" } else { "s" }
            );
            if ui
                .add_enabled(!busy, primary_button(label, theme::MASS))
                .clicked()
            {
                actions.push(Action::Delete(marked.clone(), false));
            }
            clear = ui.button("Clear").clicked();
        });
        ui.add_space(2.0);
        for &m in &marked {
            let n = tree.get(m);
            let arrival = self.mark_progress(m);
            let row = ui.scope(|ui| {
                ui.set_opacity(arrival);
                egui::Sides::new().shrink_left().height(24.0).show(
                    ui,
                    |ui| {
                        let name = egui::Label::new(&n.name).sense(Sense::click());
                        ui.add(name)
                            .on_hover_text(tree.path(m).display().to_string())
                            .clicked()
                    },
                    |ui| {
                        let cross = RichText::new("×").size(16.0).color(theme::TEXT_DIM);
                        let unmark = ui
                            .add(egui::Button::new(cross).frame(false))
                            .on_hover_text("Unmark")
                            .clicked();
                        ui.label(RichText::new(format_size(n.size)).color(theme::TEXT_DIM));
                        unmark
                    },
                )
            });
            let (go, unmark) = row.inner;
            if go {
                actions.push(Action::GoTo(m));
            }
            if unmark {
                actions.push(Action::ToggleMark(m));
            }
        }
        if clear {
            self.marked.clear();
        }
    }

    fn confirm_delete_ui(&mut self, ctx: &egui::Context) {
        let Some(pending) = &mut self.pending_delete else {
            return;
        };
        let Some(tree) = &self.tree else { return };
        let mut decision: Option<bool> = None;

        let total: u64 = pending.items.iter().map(|&i| tree.get(i).size).sum();
        let risky: Vec<PathBuf> = pending
            .items
            .iter()
            .map(|&i| tree.path(i))
            .filter(|p| ops::is_risky(p))
            .collect();

        let dialog = Frame::new()
            .fill(theme::PANEL)
            .stroke((1.0, theme::LINE))
            .corner_radius(10)
            .inner_margin(Margin::same(24));
        let modal = egui::Modal::new(egui::Id::unique("confirm_delete"))
            .frame(dialog)
            .show(ctx, |ui| {
                ui.set_width(520.0);
                let n = pending.items.len();
                let noun = if n == 1 { "item" } else { "items" };
                ui.label(strong_text(
                    if pending.permanent {
                        format!("Delete {n} {noun} permanently?")
                    } else {
                        format!("Move {n} {noun} to the Recycle Bin?")
                    },
                    20.0,
                ));
                ui.label(
                    RichText::new(format!("This frees about {}.", format_size(total)))
                        .color(theme::TEXT_DIM),
                );
                ui.add_space(8.0);
                Frame::new()
                    .fill(theme::CANVAS)
                    .corner_radius(6)
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        egui::ScrollArea::vertical()
                            .max_height(240.0)
                            .show(ui, |ui| {
                                for &i in &pending.items {
                                    let size = format_size(tree.get(i).size);
                                    egui::Sides::new().shrink_left().height(22.0).show(
                                        ui,
                                        |ui| {
                                            ui.label(tree.path(i).display().to_string());
                                        },
                                        |ui| {
                                            ui.label(RichText::new(size).color(theme::TEXT_DIM));
                                        },
                                    );
                                }
                            });
                    });
                ui.add_space(8.0);
                if !risky.is_empty() {
                    ui.label(
                        RichText::new(
                            "These look like system or profile folders. \
                         Deleting them can break Windows or your apps:",
                        )
                        .color(theme::REMOVE),
                    );
                    for p in &risky {
                        ui.label(RichText::new(p.display().to_string()).color(theme::REMOVE_TEXT));
                    }
                    ui.checkbox(
                        &mut pending.confirm_risky,
                        "I understand, delete them anyway",
                    );
                }
                ui.checkbox(
                    &mut pending.permanent,
                    "Delete permanently, skipping the Recycle Bin",
                );
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    let can = risky.is_empty() || pending.confirm_risky;
                    let button = if pending.permanent {
                        primary_button("Delete permanently", theme::REMOVE)
                    } else {
                        primary_button("Move to Recycle Bin", theme::MASS)
                    };
                    if ui.add_enabled(can, button).clicked() {
                        decision = Some(true);
                    }
                    if ui.button("Cancel").clicked() {
                        decision = Some(false);
                    }
                });
            });
        if modal.should_close() && decision.is_none() {
            decision = Some(false);
        }
        match decision {
            Some(true) => {
                let p = self.pending_delete.take().unwrap();
                self.start_delete(p.items, p.permanent);
            }
            Some(false) => self.pending_delete = None,
            None => {}
        }
    }

    fn errors_ui(&mut self, ctx: &egui::Context) {
        if !self.show_errors || self.errors.is_empty() {
            return;
        }
        let mut open = true;
        egui::Window::new("Errors")
            .open(&mut open)
            .default_width(500.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .show(ui, |ui| {
                        for e in &self.errors {
                            ui.label(e);
                        }
                    });
                if ui.button("Clear").clicked() {
                    self.errors.clear();
                }
            });
        if !open {
            self.show_errors = false;
        }
    }
}

fn delete_progress_ui(ui: &mut Ui, view: &DeleteView, now: f64, opacity: f32) {
    let p = view.progress;
    let fraction = view.fraction.value(now);
    let shown_bytes = if view.fraction.moving(now) {
        (fraction * p.total_bytes as f64).round() as u64
    } else {
        p.deleted_bytes
    };
    ui.scope(|ui| {
        ui.set_opacity(opacity);
        let (rect, _) = ui.allocate_exact_size(vec2(DELETE_BAR_WIDTH, 4.0), Sense::hover());
        theme::meter(ui.painter(), rect, fraction as f32, theme::FREED);
        ui.add_space(4.0);
        ui.label(format!(
            "Deleted {} of {} · {} of {} {}",
            format_size(shown_bytes),
            format_size(p.total_bytes),
            format_count(p.done as u64),
            format_count(p.total as u64),
            if p.total == 1 { "item" } else { "items" },
        ));
    });
}

fn scan_progress_ui(ui: &mut Ui, job: &ScanJob) {
    let p = &job.progress;
    let width = 560.0f32.min(ui.available_width() - 48.0);
    let left = ui.max_rect().center().x - width / 2.0;
    let top = ui.max_rect().top() + (ui.available_height() * 0.22).max(24.0);
    let area = Rect::from_min_size(pos2(left, top), vec2(width, ui.available_height()));
    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
        ui.label(RichText::new(format!("Scanning {}", job.path.display())).color(theme::TEXT_DIM));
        big_size(
            ui,
            &format_size(p.bytes.load(Ordering::Relaxed)),
            64.0,
            26.0,
        );
        ui.label(format!(
            "{} files in {} folders, {:.0} s so far",
            format_count(p.files.load(Ordering::Relaxed)),
            format_count(p.dirs.load(Ordering::Relaxed)),
            job.started.elapsed().as_secs_f32()
        ));
        if let Ok(cur) = p.current.try_lock() {
            ui.add(
                egui::Label::new(
                    RichText::new(cur.display().to_string())
                        .small()
                        .color(theme::TEXT_DIM),
                )
                .truncate(),
            );
        }
        ui.add_space(16.0);
        if ui.button("Cancel scan").clicked() {
            p.cancel.store(true, Ordering::Relaxed);
        }
    });
}

fn keys_legend(ui: &mut Ui) {
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
    widgets::key_legend(
        ui,
        "keys",
        &[
            ("↑ ↓", "Move through a folder"),
            ("→  ←", "Open a folder, go back"),
            ("Backspace", "Go up one folder"),
            ("Enter", "Show in Explorer"),
            ("Double-click", "Make a folder the first column"),
            ("Shift+Del", "Delete permanently"),
        ],
    );
}

fn primary_button<'a>(label: impl Into<String>, fill: Color32) -> egui::Button<'a> {
    widgets::primary_button(label, fill, theme::CANVAS)
}

fn big_size(ui: &mut Ui, text: &str, number_size: f32, unit_size: f32) {
    let (number, unit) = theme::split_size(text);
    widgets::big_value(ui, number, unit, number_size, unit_size);
}

fn paint_size(
    painter: &egui::Painter,
    right_center: egui::Pos2,
    text: &str,
    color: Option<Color32>,
) -> f32 {
    let (number, unit) = theme::split_size(text);
    widgets::ValueUnit {
        number,
        unit,
        number_color: color.unwrap_or_else(|| theme::size_color(unit)),
        unit_color: color.unwrap_or(theme::TEXT_DIM),
        unit_slot: UNIT_SLOT,
    }
    .paint(painter, right_center)
}

fn share_row(ui: &mut Ui, slot: &str, label: &str, part: u64, whole: u64, hue: Color32) {
    if whole == 0 {
        return;
    }
    let frac = part as f64 / whole as f64;
    egui::Sides::new().shrink_left().height(20.0).show(
        ui,
        |ui| {
            ui.label(RichText::new(label).color(theme::TEXT_DIM));
        },
        |ui| {
            ui.label(format!("{:.1}%", frac * 100.0));
        },
    );
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 4.0), Sense::hover());
    let id = ui.scope_id().with(("share", slot));
    let level = ui.ctx().animate_value_with_time(id, frac as f32, 0.2);
    theme::meter(ui.painter(), rect, level, hue);
    ui.add_space(6.0);
}

fn enter_arrow(painter: &egui::Painter, center: egui::Pos2, color: Color32) {
    painter.line(
        vec![
            center + vec2(-3.5, -7.0),
            center + vec2(3.5, 0.0),
            center + vec2(-3.5, 7.0),
        ],
        egui::Stroke::new(2.0, color),
    );
}

fn drive_row(ui: &mut Ui, drive: &DriveInfo, focused: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::click());
    let painter = ui.painter_at(rect);
    let used = drive.total.saturating_sub(drive.available);
    let frac = if drive.total > 0 {
        used as f32 / drive.total as f32
    } else {
        0.0
    };

    painter.rect_filled(rect, 8.0, theme::PANEL);
    let fill = Rect::from_min_size(rect.min, vec2(rect.width() * frac, rect.height()));
    let strength = if focused { 0.36 } else { 0.24 };
    painter
        .with_clip_rect(fill)
        .rect_filled(rect, 8.0, theme::tint(theme::MASS, strength));
    let edge = if focused {
        theme::LINE_STRONG
    } else {
        theme::LINE
    };
    theme::outline(&painter, rect, 8.0, edge);

    let arrow = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("focus"), focused, FOCUS_TIME);
    if arrow > 0.0 {
        enter_arrow(
            &painter,
            pos2(rect.right() - 22.0 - 4.0 * (1.0 - arrow), rect.center().y),
            theme::TEXT_STRONG.gamma_multiply(arrow),
        );
    }
    let text_right = rect.right() - DRIVE_ARROW_SLOT;

    let mount = drive.mount.display().to_string();
    let letter = painter.text(
        pos2(rect.left() + 20.0, rect.center().y),
        Align2::LEFT_CENTER,
        mount.trim_end_matches('\\'),
        theme::strong(26.0),
        theme::TEXT_STRONG,
    );
    painter.text(
        pos2(letter.right() + 14.0, rect.center().y),
        Align2::LEFT_CENTER,
        &drive.label,
        theme::body(13.5),
        theme::TEXT_DIM,
    );
    painter.text(
        pos2(text_right, rect.center().y - 10.0),
        Align2::RIGHT_CENTER,
        format!("{} free", format_size(drive.available)),
        theme::strong(15.0),
        theme::TEXT_STRONG,
    );
    painter.text(
        pos2(text_right, rect.center().y + 11.0),
        Align2::RIGHT_CENTER,
        format!("{} used of {}", format_size(used), format_size(drive.total)),
        theme::body(12.0),
        theme::TEXT_DIM,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
