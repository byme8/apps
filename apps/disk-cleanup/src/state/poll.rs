use std::sync::atomic::Ordering;
use std::sync::mpsc::TryRecvError;

use super::AppState;
use crate::ops::format_count;
use crate::tree::Tree;

impl AppState {
    pub fn poll_jobs(&mut self) {
        if let Some(job) = &self.scan {
            match job.rx.try_recv() {
                Ok(node) => {
                    let job = self.scan.take().unwrap();
                    let cancelled = job.progress.cancelled();
                    let elapsed = if crate::fixture::enabled() {
                        std::time::Duration::ZERO
                    } else {
                        job.started.elapsed()
                    };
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
                            self.reveal_requested();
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

    fn reveal_requested(&mut self) {
        let Some(relative) = self.reveal_after_scan.take() else {
            return;
        };
        let found = self
            .tree
            .as_ref()
            .and_then(|tree| tree.find(&tree.root_path.join(relative)));
        if let Some(id) = found {
            self.apply(super::Action::GoTo(id));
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
}
