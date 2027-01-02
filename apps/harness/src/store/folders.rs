use std::cmp::Reverse;
use std::path::{Component, Path, PathBuf};

use super::record::{Record, Saved};

fn without_parent_steps(folder: &Path) -> PathBuf {
    let mut plain = PathBuf::new();
    for component in folder.components() {
        match component {
            Component::ParentDir => {
                plain.pop();
            }
            _ => plain.push(component),
        }
    }
    plain
}

impl Saved {
    fn has_threads_in(&self, folder: &Path) -> bool {
        let mut listed = self.threads.iter().filter(|record| record.is_listed());
        listed.any(|record| record.folder == folder)
    }

    fn has_drafts_in(&self, folder: &Path) -> bool {
        let mut drafts = self.threads.iter().filter(|record| !record.started);
        drafts.any(|record| record.folder == folder)
    }

    fn latest_folders(&self, is_in: impl Fn(&Record) -> bool) -> impl Iterator<Item = &Path> {
        let mut used: Vec<&Record> = self.threads.iter().filter(|r| is_in(r)).collect();
        used.sort_by_key(|record| Reverse((record.used, record.id.0)));
        used.into_iter().map(|record| record.folder.as_path())
    }

    fn folders_of(&self, with_drafts: bool) -> Vec<&Path> {
        let added = self.folders.iter().rev().map(PathBuf::as_path);
        let drafts = self.latest_folders(|record| with_drafts && !record.started);
        let without_threads = added.chain(drafts).filter(|f| !self.has_threads_in(f));
        let mut known = Vec::new();
        for folder in without_threads.chain(self.latest_folders(Record::is_listed)) {
            if !known.contains(&folder) {
                known.push(folder);
            }
        }
        known
    }

    pub fn known_folders(&self) -> Vec<&Path> {
        self.folders_of(true)
    }

    pub fn start_folders<'a>(&'a self, own: &'a Path) -> Vec<&'a Path> {
        let known = self.folders_of(false).into_iter();
        let settled = self.settled_threads().into_iter();
        let settled = settled.map(|record| record.folder.as_path());
        let mut folders = vec![own];
        for folder in known.chain(settled) {
            if !folders.contains(&folder) {
                folders.push(folder);
            }
        }
        folders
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

    pub fn symbols_from(&self, folder: &Path) -> Option<&Path> {
        let folder = without_parent_steps(folder);
        let switched = self.symbol_folders.iter();
        let above = switched.filter(|on| folder.starts_with(without_parent_steps(on)));
        above
            .min_by_key(|on| without_parent_steps(on).components().count())
            .map(PathBuf::as_path)
    }

    pub fn switch_symbols(&mut self, folder: &Path, is_on: bool) {
        self.symbol_folders.retain(|on| on != folder);
        if !is_on {
            return;
        }
        self.symbol_folders.push(folder.to_path_buf());
        if !self.folders.iter().any(|added| added == folder) {
            self.folders.push(folder.to_path_buf());
        }
    }

    pub fn remove_folder(&mut self, folder: &Path) {
        self.folders.retain(|added| added != folder);
        self.symbol_folders.retain(|on| on != folder);
        if !self.has_threads_in(folder) && !self.has_drafts_in(folder) {
            self.collapsed_folders.retain(|shut| shut != folder);
            self.folder_filter.retain(|kept| kept != folder);
            self.forget_folder_board(folder);
        }
    }
}
