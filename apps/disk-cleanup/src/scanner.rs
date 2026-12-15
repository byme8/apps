//! Parallel, read-only directory scanner. Never modifies the file system.

#[cfg(unix)]
use std::collections::HashSet;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use rayon::prelude::*;

#[derive(Debug, Clone)]
pub struct ScanNode {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub files: u64,
    pub dirs: u64,
    pub modified: Option<SystemTime>,
    pub error: bool,
    pub children: Vec<ScanNode>,
}

impl ScanNode {
    /// Recompute size/files/dirs of a directory from its direct children.
    pub fn recompute_totals(&mut self) {
        if !self.is_dir {
            return;
        }
        self.size = self.children.iter().map(|c| c.size).sum();
        self.files = self.children.iter().map(|c| c.files).sum();
        self.dirs = self.children.iter().map(|c| c.dirs + c.is_dir as u64).sum();
    }
}

/// Live counters shared between the scanning threads and the UI.
#[derive(Default)]
pub struct Progress {
    pub files: AtomicU64,
    pub dirs: AtomicU64,
    pub bytes: AtomicU64,
    pub errors: AtomicU64,
    pub cancel: AtomicBool,
    pub current: Mutex<PathBuf>,
}

impl Progress {
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}

struct ScanCtx<'a> {
    progress: &'a Progress,
    #[cfg(unix)]
    root_dev: u64,
    #[cfg(unix)]
    seen_dirs: Mutex<HashSet<(u64, u64)>>,
    #[cfg(unix)]
    seen_files: Mutex<HashSet<(u64, u64)>>,
}

impl<'a> ScanCtx<'a> {
    fn new(progress: &'a Progress, root_md: &fs::Metadata) -> Self {
        #[cfg(unix)]
        let mut seen_dirs = HashSet::new();
        #[cfg(unix)]
        seen_dirs.insert((root_md.dev(), root_md.ino()));
        #[cfg(not(unix))]
        let _ = root_md;
        Self {
            progress,
            #[cfg(unix)]
            root_dev: root_md.dev(),
            #[cfg(unix)]
            seen_dirs: Mutex::new(seen_dirs),
            #[cfg(unix)]
            seen_files: Mutex::new(HashSet::new()),
        }
    }

    fn enter_dir(&self, path: &Path, md: &fs::Metadata) -> bool {
        #[cfg(target_os = "macos")]
        if path == Path::new("/System/Volumes/Data") {
            return false;
        }
        #[cfg(unix)]
        {
            if md.dev() != self.root_dev {
                return false;
            }
            self.seen_dirs.lock().unwrap().insert((md.dev(), md.ino()))
        }
        #[cfg(not(unix))]
        {
            let _ = (path, md);
            true
        }
    }

    fn file_size(&self, md: &fs::Metadata) -> u64 {
        if md.file_type().is_symlink() {
            return 0;
        }
        #[cfg(unix)]
        {
            if md.nlink() > 1 && !self.seen_files.lock().unwrap().insert((md.dev(), md.ino())) {
                return 0;
            }
            md.blocks().saturating_mul(512)
        }
        #[cfg(not(unix))]
        md.len()
    }
}

/// Scan `path` recursively. Symlinks, junctions, cross-device mounts, macOS APFS
/// firmlink duplicates, and duplicate hard links are not double-counted.
pub fn scan(path: &Path, progress: &Arc<Progress>) -> ScanNode {
    let name = path.to_string_lossy().into_owned();
    let pool = rayon::ThreadPoolBuilder::new()
        .stack_size(16 * 1024 * 1024)
        .build()
        .expect("failed to build thread pool");
    pool.install(|| match fs::symlink_metadata(path) {
        Ok(md) if md.is_dir() => {
            let ctx = ScanCtx::new(progress, &md);
            scan_dir(path, name, md.modified().ok(), &ctx)
        }
        Ok(md) => ScanNode {
            name,
            is_dir: false,
            size: ScanCtx::new(progress, &md).file_size(&md),
            files: 1,
            dirs: 0,
            modified: md.modified().ok(),
            error: false,
            children: vec![],
        },
        Err(_) => ScanNode {
            name,
            is_dir: true,
            size: 0,
            files: 0,
            dirs: 0,
            modified: None,
            error: true,
            children: vec![],
        },
    })
}

fn scan_dir(
    path: &Path,
    name: String,
    modified: Option<SystemTime>,
    ctx: &ScanCtx<'_>,
) -> ScanNode {
    let progress = ctx.progress;
    progress.dirs.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut cur) = progress.current.try_lock() {
        *cur = path.to_path_buf();
    }

    let mut node = ScanNode {
        name,
        is_dir: true,
        size: 0,
        files: 0,
        dirs: 0,
        modified,
        error: false,
        children: Vec::new(),
    };
    if progress.cancelled() {
        return node;
    }

    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(_) => {
            node.error = true;
            progress.errors.fetch_add(1, Ordering::Relaxed);
            return node;
        }
    };

    let mut subdirs = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => {
                node.error = true;
                progress.errors.fetch_add(1, Ordering::Relaxed);
                continue;
            }
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        // On Windows this comes from the directory listing itself, so it is cheap.
        let md = match entry.metadata() {
            Ok(m) => m,
            Err(_) => {
                node.error = true;
                progress.errors.fetch_add(1, Ordering::Relaxed);
                continue;
            }
        };
        let ft = md.file_type();
        if ft.is_dir() && !ft.is_symlink() {
            let child_path = entry.path();
            if ctx.enter_dir(&child_path, &md) {
                subdirs.push((child_path, name, md.modified().ok()));
            }
        } else {
            let size = ctx.file_size(&md);
            progress.files.fetch_add(1, Ordering::Relaxed);
            progress.bytes.fetch_add(size, Ordering::Relaxed);
            node.children.push(ScanNode {
                name,
                is_dir: false,
                size,
                files: 1,
                dirs: 0,
                modified: md.modified().ok(),
                error: false,
                children: vec![],
            });
        }
    }

    let dirs: Vec<ScanNode> = subdirs
        .into_par_iter()
        .map(|(p, n, m)| scan_dir(&p, n, m, ctx))
        .collect();
    node.error |= dirs.iter().any(|d| d.error);
    node.children.extend(dirs);
    node.recompute_totals();
    node
}

#[cfg(test)]
#[path = "scanner_tests.rs"]
mod tests;
