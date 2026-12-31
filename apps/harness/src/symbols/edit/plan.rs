use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use crate::files::list::SOURCE_MAX;

use super::super::address::Address;
use super::super::project::Project;
use super::super::{File, Files};
use super::refusal::Refusal;
use super::splice::{self, Splice, Touched};
use super::{Change, Diff, create, resolve, syntax};

#[derive(Debug)]
pub struct Planned {
    pub inside: String,
    pub path: String,
    pub full: PathBuf,
    pub old: Option<String>,
    pub new: String,
    pub touched: Vec<Touched>,
    pub around: Vec<String>,
    pub deleted: Vec<String>,
}

impl Planned {
    pub fn into_diff(self) -> Diff {
        Diff {
            path: self.path,
            full: self.full,
            old: self.old,
            new: self.new,
        }
    }
}

pub fn plan(
    project: &Project,
    files: &mut Files,
    changes: &[Change],
) -> Result<Vec<Planned>, String> {
    if changes.is_empty() {
        return Err("Nothing was written: the edit holds no change.".into());
    }
    for change in changes {
        freshen(project, files, change)?;
    }
    let mut splices: BTreeMap<String, Vec<Splice>> = BTreeMap::new();
    let mut created: BTreeMap<String, Planned> = BTreeMap::new();
    let mut refusal = Refusal::default();
    for change in changes {
        if let Change::Create { path, text } = change {
            match create::create(project, path, text) {
                Ok(new) if created.contains_key(&new.inside) => {
                    refusal.reason(format!("{} is created twice in this edit.", new.path));
                }
                Ok(new) => {
                    created.insert(new.inside.clone(), new);
                }
                Err(reason) => refusal.reason(reason),
            }
            continue;
        }
        match resolve::resolve(project, files, change) {
            Ok((inside, made)) => splices.entry(inside).or_default().extend(made),
            Err(problem) => refusal.add(problem),
        }
    }
    let mut planned: Vec<Planned> = created.into_values().collect();
    for (inside, splices) in splices {
        match spliced(project, files, &inside, splices) {
            Ok(file) => planned.push(file),
            Err(reason) => refusal.reason(reason),
        }
    }
    for file in &planned {
        if file.new.len() as u64 > SOURCE_MAX {
            refusal.reason(format!(
                "{} would be over {} MB, and the symbol tools could no longer read it.",
                file.path,
                SOURCE_MAX / (1024 * 1024)
            ));
        }
    }
    refusal.into_result()?;
    planned.retain(|file| file.old.as_ref() != Some(&file.new));
    if planned.is_empty() {
        return Err("Nothing was written: the edit changes nothing.".into());
    }
    planned.sort_by(|a, b| a.inside.cmp(&b.inside));
    Ok(planned)
}

fn spliced(
    project: &Project,
    files: &Files,
    inside: &str,
    splices: Vec<Splice>,
) -> Result<Planned, String> {
    let source = &files.get(project, inside)?.source;
    let deleted = splices
        .iter()
        .filter_map(|splice| splice.deleted.clone())
        .collect();
    let around = splices
        .iter()
        .flat_map(|splice| splice.around.clone())
        .collect();
    let (new, touched) = splice::apply(source, splices)?;
    Ok(Planned {
        inside: inside.to_string(),
        path: project.shown(inside),
        full: project.root.join(inside),
        old: Some(source.clone()),
        new,
        touched,
        around,
        deleted,
    })
}

fn freshen(project: &Project, files: &mut Files, change: &Change) -> Result<(), String> {
    let (Change::Replace { address, .. }
    | Change::Text { address, .. }
    | Change::Delete { address }
    | Change::Insert { address, .. }) = change
    else {
        return Ok(());
    };
    let place = Address::parse(address)
        .and_then(|asked| project.locate(&asked.path))
        .and_then(|full| Ok((project.within_root(&full)?, full)));
    let Ok((inside, full)) = place else {
        return Ok(());
    };
    let Some(known) = files.known(project, &inside) else {
        return Ok(());
    };
    let source = fs::read_to_string(&full).map_err(|error| {
        format!(
            "Nothing was written. {} cannot be read: {error}",
            project.shown(&inside)
        )
    })?;
    if source != known.source {
        let file = File {
            size: source.len() as u64,
            changed: known.changed,
            symbols: syntax::symbols(&inside, &source)?,
            source,
        };
        files.found.insert(inside, Arc::new(file));
    }
    Ok(())
}
