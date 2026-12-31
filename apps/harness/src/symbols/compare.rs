use std::fs::{self, Metadata};
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError};
use std::time::SystemTime;

use serde::Serialize;

use super::project::Project;
use super::{File, Files, Index};

const RUNS_KEPT: usize = 64;
const FILES_LISTED: usize = 200;
const FILE_TEXT_MAX: usize = 256 * 1024;
const RUN_TEXT_MAX: usize = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunKey {
    pub thread: u64,
    pub session: u64,
    pub run: String,
}

#[derive(Debug)]
pub struct Kept {
    key: RunKey,
    project: Project,
    files: Files,
    began: SystemTime,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum What {
    Changed,
    Made,
    Deleted,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Change {
    pub path: PathBuf,
    pub address: String,
    pub what: What,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new: Option<String>,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Changes {
    pub files: Vec<Change>,
    pub left_out: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

struct Difference<'a> {
    inside: &'a str,
    what: What,
    texts: Option<(Option<&'a str>, &'a str)>,
}

#[cfg(unix)]
fn is_touched_since(about: &Metadata, began: SystemTime) -> bool {
    use std::os::unix::fs::MetadataExt;

    let since = began.duration_since(SystemTime::UNIX_EPOCH);
    let began = since.map_or((0, 0), |since| {
        let seconds = i64::try_from(since.as_secs()).unwrap_or(i64::MAX);
        (seconds, i64::from(since.subsec_nanos()))
    });
    (about.ctime(), about.ctime_nsec()) >= began
}

#[cfg(not(unix))]
fn is_touched_since(_: &Metadata, _: SystemTime) -> bool {
    true
}

fn is_same(old: &File, new: &Metadata) -> bool {
    new.len() == old.size && new.modified().is_ok_and(|changed| changed == old.changed)
}

fn left<'a>(root: &Path, inside: &'a str, old: &'a File) -> Option<Difference<'a>> {
    let (what, texts) = match fs::symlink_metadata(root.join(inside)) {
        Ok(about) if is_same(old, &about) => return None,
        Ok(_) => (What::Changed, None),
        Err(_) => (What::Deleted, Some((Some(old.source.as_str()), ""))),
    };
    Some(Difference {
        inside,
        what,
        texts,
    })
}

fn stayed<'a>(inside: &'a str, old: &'a Arc<File>, new: &'a Arc<File>) -> Option<Difference<'a>> {
    let is_same = Arc::ptr_eq(old, new) || old.source == new.source;
    (!is_same).then(|| Difference {
        inside,
        what: What::Changed,
        texts: Some((Some(&old.source), &new.source)),
    })
}

fn differences<'a>(kept: &'a Kept, now: &'a Files) -> Vec<Difference<'a>> {
    let root = &kept.project.root;
    let before = &kept.files.found;
    let mut found: Vec<_> = before
        .iter()
        .filter_map(|(inside, old)| match now.found.get(inside) {
            Some(new) => stayed(inside, old, new),
            None => left(root, inside, old),
        })
        .collect();
    let entered = now.found.iter().filter(|(inside, _)| {
        let about = || fs::symlink_metadata(root.join(inside));
        !before.contains_key(*inside)
            && about().is_ok_and(|about| is_touched_since(&about, kept.began))
    });
    found.extend(entered.map(|(inside, new)| Difference {
        inside,
        what: What::Made,
        texts: Some((None, &new.source)),
    }));
    found.sort_by_key(|one| one.inside);
    found
}

fn listed(project: &Project, found: &[Difference]) -> Changes {
    let mut room = RUN_TEXT_MAX;
    let shown = found.iter().take(FILES_LISTED).map(|one| {
        let long = |(old, new): &(Option<&str>, &str)| old.map_or(0, str::len) + new.len();
        let texts = one
            .texts
            .filter(|texts| long(texts) <= room.min(FILE_TEXT_MAX));
        room -= texts.as_ref().map_or(0, long);
        Change {
            path: project.root.join(one.inside),
            address: project.shown(one.inside),
            what: one.what,
            old: texts.and_then(|(old, _)| old.map(str::to_string)),
            new: texts.map(|(_, new)| new.to_string()),
        }
    });
    Changes {
        files: shown.collect(),
        left_out: found.len().saturating_sub(FILES_LISTED),
        problem: None,
    }
}

impl Index {
    pub fn keep(&self, folder: &Path, key: RunKey) -> Result<(), String> {
        let began = SystemTime::now();
        let project = Project::of(folder)?;
        let files = self.files(&project)?;
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.retain(|one| one.key.thread != key.thread || one.key.session == key.session);
        while kept.len() >= RUNS_KEPT {
            kept.pop_front();
        }
        kept.push_back(Kept {
            key,
            project,
            files,
            began,
        });
        Ok(())
    }

    pub fn compare(&self, key: &RunKey) -> Result<Changes, String> {
        let kept = {
            let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
            let at = kept.iter().position(|one| one.key == *key);
            at.and_then(|at| kept.remove(at))
        };
        let kept = kept.ok_or("The state of the source files before this run is not known.")?;
        let now = self.files(&kept.project)?;
        let mut changes = listed(&kept.project, &differences(&kept, &now));
        if kept.files.capped || now.capped {
            changes.problem = Some(
                "the project has more files than the index takes, so some may be missing".into(),
            );
        }
        Ok(changes)
    }
}
