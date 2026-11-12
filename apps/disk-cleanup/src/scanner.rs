//! Parallel, read-only directory scanner. Never modifies the file system.

use std::fs;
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

/// Scan `path` recursively. Symlinks and junctions are not followed (they are
/// counted as zero-size entries) so nothing is counted twice and loops are impossible.
pub fn scan(path: &Path, progress: &Arc<Progress>) -> ScanNode {
    let name = path.to_string_lossy().into_owned();
    let pool = rayon::ThreadPoolBuilder::new()
        .stack_size(16 * 1024 * 1024)
        .build()
        .expect("failed to build thread pool");
    pool.install(|| match fs::symlink_metadata(path) {
        Ok(md) if md.is_dir() => scan_dir(path, name, md.modified().ok(), progress),
        Ok(md) => ScanNode {
            name,
            is_dir: false,
            size: md.len(),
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
    progress: &Progress,
) -> ScanNode {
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
            subdirs.push((entry.path(), name, md.modified().ok()));
        } else {
            let size = if ft.is_symlink() { 0 } else { md.len() };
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
        .map(|(p, n, m)| scan_dir(&p, n, m, progress))
        .collect();
    node.error |= dirs.iter().any(|d| d.error);
    node.children.extend(dirs);
    node.recompute_totals();
    node
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_own_source_dir() {
        // Read-only scan of this crate's own src/ directory.
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let progress = Arc::new(Progress::default());
        let node = scan(&src, &progress);
        assert!(node.is_dir);
        assert!(node.children.iter().any(|c| c.name == "scanner.rs"));
        let expected: u64 = fs::read_dir(&src)
            .unwrap()
            .map(|e| e.unwrap().metadata().unwrap())
            .filter(|m| m.is_file())
            .map(|m| m.len())
            .sum();
        assert!(node.size >= expected);
        assert_eq!(progress.files.load(Ordering::Relaxed), node.files);
    }
}
