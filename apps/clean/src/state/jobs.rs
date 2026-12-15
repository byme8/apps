use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

use super::queries::inside_any;
use super::{AppState, DELETE_PROGRESS_TIME};
use crate::ops::format_count;
use crate::scanner::{self, Progress, ScanNode};
use crate::tree::NodeId;
use ui_kit_gpui::motion::Tween;

pub struct ScanJob {
    pub path: PathBuf,
    pub target: Option<NodeId>,
    pub progress: Arc<Progress>,
    pub(super) rx: Receiver<ScanNode>,
    pub started: Instant,
}

pub(super) struct DeleteJob {
    pub(super) rx: Receiver<(NodeId, PathBuf, Result<(), String>)>,
    pub(super) sizes: HashMap<NodeId, u64>,
    pub(super) progress: DeleteProgress,
    pub(super) permanent: bool,
    pub(super) removed: usize,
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

pub type Job = Box<dyn FnOnce() + Send>;
pub type Spawner = Rc<dyn Fn(Job)>;

pub fn thread_spawner() -> Spawner {
    Rc::new(|job| {
        std::thread::spawn(job);
    })
}

impl AppState {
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

    pub(super) fn request_delete(&mut self, items: Vec<NodeId>, permanent: bool) {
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

    pub(super) fn start_delete(&mut self, items: Vec<NodeId>, permanent: bool) {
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
}
