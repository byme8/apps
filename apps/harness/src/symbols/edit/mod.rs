mod answer;
mod create;
mod plan;
mod refusal;
mod resolve;
mod space;
mod splice;
mod syntax;
mod write;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::Deserialize;

use super::Index;
use super::project::Project;
use plan::Planned;

static WRITING: Mutex<()> = Mutex::new(());

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Place {
    Before,
    After,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Change {
    Replace {
        address: String,
        text: String,
    },
    #[serde(rename = "change")]
    Text {
        address: String,
        old: String,
        new: String,
    },
    Delete {
        address: String,
    },
    Insert {
        address: String,
        place: Place,
        text: String,
    },
    Create {
        path: String,
        text: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diff {
    pub path: String,
    pub full: PathBuf,
    pub old: Option<String>,
    pub new: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edited {
    pub text: String,
    pub files: Vec<Diff>,
    pub failed: bool,
}

impl Index {
    pub fn plan_edit(&self, folder: &Path, changes: &[Change]) -> Result<Vec<Diff>, String> {
        let project = Project::of(folder)?;
        let planned = self.planned(&project, changes)?;
        Ok(planned.into_iter().map(Planned::into_diff).collect())
    }

    pub fn edit(
        &self,
        folder: &Path,
        changes: &[Change],
        approved: &[PathBuf],
    ) -> Result<Edited, String> {
        let project = Project::of(folder)?;
        self.files(&project)?;
        let writing = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
        let mut planned = self.planned(&project, changes)?;
        if let Some(moved) = planned.iter().find(|file| !approved.contains(&file.full)) {
            return Err(format!(
                "Nothing was written. {} now leads to {}, which is not what was approved. Edit again.",
                moved.path,
                moved.full.display()
            ));
        }
        let checked = planned
            .iter()
            .map(syntax::check)
            .collect::<Result<Vec<_>, _>>()?;
        let written = write::write(&planned)?;
        drop(writing);
        let unwritten = planned.split_off(written.count);
        let hidden = self.hidden(&project, &planned);
        let text = answer::answer(
            &planned,
            &checked,
            &hidden,
            &unwritten,
            written.failure.as_deref(),
        );
        Ok(Edited {
            text,
            files: planned.into_iter().map(Planned::into_diff).collect(),
            failed: written.failure.is_some(),
        })
    }

    fn planned(&self, project: &Project, changes: &[Change]) -> Result<Vec<Planned>, String> {
        let mut files = self.files(project)?;
        plan::plan(project, &mut files, changes)
    }

    fn hidden(&self, project: &Project, written: &[Planned]) -> Vec<String> {
        if written.iter().all(|file| file.old.is_some()) {
            return Vec::new();
        }
        let Ok(files) = self.files(project) else {
            return Vec::new();
        };
        written
            .iter()
            .filter(|file| files.known(project, &file.inside).is_none())
            .map(|file| file.path.clone())
            .collect()
    }
}
