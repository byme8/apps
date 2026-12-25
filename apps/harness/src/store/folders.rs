use std::cmp::Reverse;
use std::path::{Path, PathBuf};

use super::record::{Record, Saved};

impl Saved {
    fn has_threads_in(&self, folder: &Path) -> bool {
        let mut started = self.threads.iter().filter(|record| record.started);
        started.any(|record| record.folder == folder)
    }

    pub fn known_folders(&self) -> Vec<&Path> {
        let mut used: Vec<&Record> = self.threads.iter().filter(|r| r.started).collect();
        used.sort_by_key(|record| Reverse((record.used, record.id.0)));
        let added = self.folders.iter().rev().map(PathBuf::as_path);
        let mut known: Vec<&Path> = added.filter(|f| !self.has_threads_in(f)).collect();
        for record in used {
            if !known.contains(&record.folder.as_path()) {
                known.push(&record.folder);
            }
        }
        known
    }

    pub fn filtered_folders(&self) -> Vec<&Path> {
        let mut known = self.known_folders();
        known.retain(|folder| self.folder_filter.iter().any(|kept| kept == folder));
        known
    }

    pub fn add_folder(&mut self, folder: PathBuf) {
        self.folders.retain(|added| *added != folder);
        self.collapsed_folders.retain(|shut| *shut != folder);
        if !self.filtered_folders().is_empty() && !self.folder_filter.contains(&folder) {
            self.folder_filter.push(folder.clone());
        }
        self.folders.push(folder);
    }

    pub fn remove_folder(&mut self, folder: &Path) {
        self.folders.retain(|added| added != folder);
        if !self.has_threads_in(folder) {
            self.collapsed_folders.retain(|shut| shut != folder);
            self.folder_filter.retain(|kept| kept != folder);
        }
    }
}
