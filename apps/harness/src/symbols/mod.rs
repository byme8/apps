mod address;
mod answer;
pub mod compare;
pub mod edit;
mod index;
mod indexed;
mod language;
mod outline;
mod parse;
mod project;
mod read;
mod rust;
mod search;
mod symbol;
#[cfg(test)]
mod tests;
mod typescript;
mod uses;

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use serde::Deserialize;

use index::{File, Files, is_source};
use project::Project;

const WAIT_MAX: Duration = Duration::from_secs(60);

type Shared = Arc<Mutex<Files>>;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Place {
    pub folder: PathBuf,
    #[serde(default)]
    pub without: Vec<PathBuf>,
}

#[derive(Clone, Debug, Default)]
pub struct Index {
    projects: Arc<Mutex<HashMap<PathBuf, Shared>>>,
    kept: Arc<Mutex<VecDeque<compare::Kept>>>,
}

impl Index {
    pub fn outline(&self, place: &Place, paths: &[String], from: usize) -> Result<String, String> {
        let (project, files) = self.open(place)?;
        outline::outline(&project, &files, paths, from)
    }

    pub fn read(&self, place: &Place, address: &str, from: usize) -> Result<String, String> {
        let (project, files) = self.open(place)?;
        read::read(&project, &files, address, from)
    }

    pub fn search(&self, place: &Place, query: &str, from: usize) -> Result<String, String> {
        let (project, files) = self.open(place)?;
        search::search(&project, &files, query, from)
    }

    pub fn uses(
        &self,
        place: &Place,
        text: &str,
        partial: bool,
        from: usize,
    ) -> Result<String, String> {
        let (project, files) = self.open(place)?;
        uses::uses(&project, &files, text, partial, from)
    }

    pub fn sources(&self, folder: &Path) -> Result<Vec<PathBuf>, String> {
        let project = Project::of(folder)?;
        let files = self.files(&project)?;
        let found = files.found.keys();
        Ok(found.map(|inside| project.root.join(inside)).collect())
    }

    fn open(&self, place: &Place) -> Result<(Project, Files), String> {
        let project = Project::of(&place.folder)?;
        let mut files = self.files(&project)?;
        for path in &place.without {
            if let Ok(inside) = project.within_root(path) {
                files.found.remove(&inside);
            }
        }
        Ok((project, files))
    }

    fn files(&self, project: &Project) -> Result<Files, String> {
        let shared = self.shared(&project.root);
        let project = project.clone();
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let mut files = shared.lock().unwrap_or_else(PoisonError::into_inner);
            let answer = files.refresh(&project).map(|()| files.clone());
            drop(files);
            let _ = sender.send(answer);
        });
        receiver
            .recv_timeout(WAIT_MAX)
            .unwrap_or_else(|error| match error {
                RecvTimeoutError::Timeout => {
                    Err("The index of the project is still being built. Try again.".into())
                }
                RecvTimeoutError::Disconnected => {
                    Err("The index of the project could not be built.".into())
                }
            })
    }

    fn shared(&self, root: &Path) -> Shared {
        let mut projects = self.projects.lock().unwrap_or_else(PoisonError::into_inner);
        projects.retain(|root, _| root.is_dir());
        projects.entry(root.to_path_buf()).or_default().clone()
    }
}
