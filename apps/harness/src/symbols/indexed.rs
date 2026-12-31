use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::project::Project;
use super::{Files, Index, is_source};

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Indexed {
    pub at: usize,
    pub address: String,
    pub inside: usize,
}

struct Asked {
    at: usize,
    inside: String,
    is_folder: bool,
}

fn asked(project: &Project, at: usize, path: &Path) -> Result<Option<Asked>, String> {
    let full = match project.locate_known(path) {
        Ok(full) => full,
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            return Ok(None);
        }
        Err(error) => return Err(format!("{} cannot be opened: {error}", path.display())),
    };
    let Ok(inside) = project.within_root(&full) else {
        let holds_all = project.root.starts_with(&full);
        return Ok(holds_all.then(|| Asked {
            at,
            inside: String::new(),
            is_folder: true,
        }));
    };
    let is_folder = full.is_dir();
    Ok((is_folder || is_source(&inside)).then_some(Asked {
        at,
        inside,
        is_folder,
    }))
}

fn below<'a>(files: &'a Files, folder: &str) -> impl Iterator<Item = &'a String> {
    let start = if folder.is_empty() {
        String::new()
    } else {
        format!("{folder}/")
    };
    files
        .found
        .range(start.clone()..)
        .map(|(path, _)| path)
        .take_while(move |path| path.starts_with(&start))
}

fn found(project: &Project, files: &Files, asked: &Asked) -> Result<Option<Indexed>, String> {
    let Asked {
        at,
        inside,
        is_folder,
    } = asked;
    if *is_folder {
        let mut below = below(files, inside);
        return Ok(below.next().map(|first| Indexed {
            at: *at,
            address: project.shown(first),
            inside: 1 + below.count(),
        }));
    }
    let address = project.shown(inside);
    if files.known(project, inside).is_some() {
        return Ok(Some(Indexed {
            at: *at,
            address,
            inside: 0,
        }));
    }
    if files.capped {
        return Err(format!(
            "The project has more files than the index takes, so it is not known whether {address} is one of them."
        ));
    }
    fs::File::open(project.root.join(inside))
        .map(|_| None)
        .map_err(|error| format!("{address} cannot be read: {error}"))
}

impl Index {
    pub fn indexed(&self, folder: &Path, paths: &[PathBuf]) -> Result<Vec<Indexed>, String> {
        let project = Project::of(folder)?;
        let mut wanted = Vec::new();
        for (at, path) in paths.iter().enumerate() {
            wanted.extend(asked(&project, at, path)?);
        }
        if wanted.is_empty() {
            return Ok(Vec::new());
        }
        let files = self.files(&project)?;
        let found = wanted
            .iter()
            .filter_map(|asked| found(&project, &files, asked).transpose());
        found.collect()
    }
}
