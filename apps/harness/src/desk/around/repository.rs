use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::desk::{Desk, Note, WindowName, aside};
use crate::link::around::details::{Repo, Web};
use crate::repository::{self, Repository};
use crate::thread::ThreadId;

#[derive(Default)]
struct Known {
    repository: Option<Repository>,
    is_fresh: bool,
    is_reading: bool,
}

#[derive(Default)]
pub struct Repositories(BTreeMap<PathBuf, Known>);

fn shown(repository: &Repository) -> Repo {
    let changes = &repository.changes;
    Repo {
        branch: repository.branch.clone(),
        files: changes.files,
        added: changes.added as usize,
        removed: changes.removed as usize,
        opens_git: repository.git_app.is_some(),
        web: repository.web.as_ref().map(|web| Web {
            site: web.site.clone(),
            url: web.url.clone(),
            is_github: web.is_github,
        }),
    }
}

impl Repositories {
    fn at(&self, folder: &Path) -> Option<&Repository> {
        self.0.get(folder)?.repository.as_ref()
    }

    pub fn shown_at(&self, folder: &Path) -> Option<Repo> {
        self.at(folder).map(shown)
    }

    fn expire(&mut self) {
        for known in self.0.values_mut() {
            known.is_fresh = false;
        }
    }

    fn begin_reading(&mut self, open: &BTreeMap<PathBuf, bool>) -> Vec<PathBuf> {
        self.0.retain(|folder, _| open.contains_key(folder));
        let watched = open.iter().filter(|(_, is_watched)| **is_watched);
        let mut to_read = Vec::new();
        for (folder, _) in watched {
            let known = self.0.entry(folder.clone()).or_default();
            if !known.is_fresh && !known.is_reading {
                known.is_fresh = true;
                known.is_reading = true;
                to_read.push(folder.clone());
            }
        }
        to_read
    }
}

impl Desk {
    #[cfg(test)]
    pub(in crate::desk) fn is_reading_repository(&self) -> bool {
        let mut known = self.around.repositories.0.values();
        known.any(|known| known.is_reading)
    }

    pub(super) fn watch_details(&mut self, name: WindowName, is_seen: bool) {
        let Some(window) = self.window_mut(name) else {
            return;
        };
        let was_seen = std::mem::replace(&mut window.around.watches, is_seen);
        if is_seen && !was_seen {
            self.around.repositories.expire();
        }
    }

    pub(super) fn follow_repositories(&mut self) {
        let mut open: BTreeMap<PathBuf, bool> = BTreeMap::new();
        for window in &self.windows {
            if let Some(folder) = window.thread().and_then(|thread| self.folder_of(thread)) {
                *open.entry(folder).or_default() |= window.around.watches;
            }
        }
        for folder in self.around.repositories.begin_reading(&open) {
            let inbox = self.inbox.clone();
            aside("harness-repository", move || {
                let repository = repository::read(&folder);
                let _ = inbox.send(Note::Repository { folder, repository });
            });
        }
    }

    pub(in crate::desk) fn repository_read(
        &mut self,
        folder: PathBuf,
        repository: Option<Repository>,
    ) {
        if let Some(known) = self.around.repositories.0.get_mut(&folder) {
            known.repository = repository;
            known.is_reading = false;
        }
    }

    pub(super) fn open_changes(&self, thread: ThreadId) {
        let folder = self.folder_of(thread);
        let repository = folder.and_then(|folder| self.around.repositories.at(&folder));
        if let Some(app) = repository.and_then(|repository| repository.git_app.clone()) {
            self.host.open_changes(app);
        }
    }

    pub(in crate::desk) fn turn_ended(&mut self, _: ThreadId) {
        self.around.repositories.expire();
    }

    pub(in crate::desk) fn window_active(&mut self, _: WindowName) {
        self.around.repositories.expire();
    }
}
