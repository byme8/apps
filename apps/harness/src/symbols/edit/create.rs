use std::fs;
use std::path::PathBuf;

use crate::files::list;

use super::super::is_source;
use super::super::project::Project;
use super::plan::Planned;
use super::splice::Touched;

pub fn create(project: &Project, path: &str, text: &str) -> Result<Planned, String> {
    if !is_source(path) {
        return Err(format!(
            "{path} is not a source file that the symbol tools know. Create it with Write."
        ));
    }
    let (full, old) = if fs::symlink_metadata(project.folder.join(path)).is_ok() {
        if fs::metadata(project.folder.join(path)).is_err() {
            return Err(format!("{path} is a link that leads nowhere."));
        }
        let full = project.locate(path)?;
        (full, Some(String::new()))
    } else {
        (fresh(project, path)?, None)
    };
    let inside = project.within_root(&full)?;
    if inside
        .split('/')
        .any(|part| part.eq_ignore_ascii_case(".git"))
    {
        return Err(format!("{path} is in git's own folder."));
    }
    if let Some(reason) = list::left_out(&project.root, project.in_git, &inside)? {
        let way = if old.is_some() {
            "Change it with Edit or Write."
        } else {
            "Make it with Write."
        };
        return Err(format!(
            "{path} would not be indexed, because {reason}, and the symbol tools could not change \
             it. {way}"
        ));
    }
    let is_empty = |about: fs::Metadata| about.is_file() && about.len() == 0;
    if old.is_some() && !fs::metadata(&full).is_ok_and(is_empty) {
        return Err(format!(
            "{path} exists already. Read its outline and edit its symbols."
        ));
    }
    Ok(Planned {
        path: project.shown(&inside),
        inside,
        full,
        old,
        new: text.to_string(),
        touched: vec![Touched {
            range: 0..text.len(),
            old: None,
            new: 0..text.len(),
            in_container: false,
        }],
        around: Vec::new(),
        deleted: Vec::new(),
    })
}

fn fresh(project: &Project, path: &str) -> Result<PathBuf, String> {
    let asked = project.folder.join(path);
    let mut rest = Vec::new();
    let mut at = asked.as_path();
    while fs::symlink_metadata(at).is_err() {
        let (Some(name), Some(parent)) = (at.file_name(), at.parent()) else {
            return Err(format!("{path} goes up from a folder that does not exist."));
        };
        rest.push(name);
        at = parent;
    }
    let mut full = project.locate(&at.to_string_lossy())?;
    if !full.is_dir() {
        return Err(format!("{} is not a folder.", full.display()));
    }
    full.extend(rest.iter().rev());
    Ok(full)
}
