use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::time::Duration;

use super::cmd::GitResult;
use super::history::{Draft, Kind, Known, Op, Stamp};
use super::history_check::{Names, inside};
use super::history_git;
use super::history_label;
use super::history_paths::{Compare, lay_over};
use super::history_read::{self, look, touched_since};
use super::history_scan::{Scan, common_dir, git_dir};

const LOCK_AGE: Duration = Duration::from_secs(60);

#[derive(Clone, Default)]
pub struct Context {
    pub op: Option<Op>,
    pub away: bool,
}

pub enum Outcome {
    Settled(Box<Known>, Option<Draft>),
    Unsettled,
}

fn git_running(root: &Path) -> bool {
    std::fs::metadata(git_dir(root).join("index.lock"))
        .and_then(|m| m.modified())
        .is_ok_and(|at| at.elapsed().is_ok_and(|age| age < LOCK_AGE))
}

fn ambiguous<'a>(paths: impl Iterator<Item = &'a String>) -> HashSet<&'a str> {
    let mut seen: HashMap<String, &str> = HashMap::new();
    let mut twice = HashSet::new();
    for path in paths {
        if let Some(other) = seen.insert(path.to_lowercase(), path) {
            twice.extend([other, path.as_str()]);
        }
    }
    twice
}

fn stamps_of(root: &Path, paths: &BTreeSet<String>) -> BTreeMap<String, Stamp> {
    let twice = ambiguous(paths.iter());
    let mut names = Names::default();
    let mut reached: HashMap<&str, bool> = HashMap::new();
    let mut stamps = BTreeMap::new();
    for path in paths {
        let dir = path.rsplit_once('/').map_or("", |(dir, _)| dir);
        let reached = *reached
            .entry(dir)
            .or_insert_with(|| dir.is_empty() || inside(root, dir));
        let named = !twice.contains(path.as_str()) || names.exact(root, path);
        let stamp = if reached && named {
            look(root, path)
        } else {
            Stamp::Nothing
        };
        stamps.insert(path.clone(), stamp);
    }
    stamps
}

pub fn compare(
    root: &Path,
    known: Option<&Known>,
    mut scan: Scan,
    context: Context,
) -> GitResult<Outcome> {
    if git_running(root) {
        return Ok(Outcome::Unsettled);
    }
    let empty = Known::default();
    let first = known.is_none();
    let known = known.unwrap_or(&empty);
    let exclude = look(&common_dir(root), "info/exclude");
    let diff = if first || known.head == scan.head {
        BTreeMap::new()
    } else {
        history_git::diff(root, known.head.as_deref(), scan.head.as_deref())?
    };
    let conflicts: Vec<String> = scan
        .listed
        .iter()
        .filter(|(_, l)| l.conflicted)
        .map(|(p, _)| p.clone())
        .collect();
    if let Some(head) = scan.head.as_deref().filter(|_| !conflicts.is_empty()) {
        let names: Vec<&str> = conflicts.iter().map(String::as_str).collect();
        for (path, blob) in history_git::blobs_at(root, head, &names)? {
            if let Some(l) = scan.listed.get_mut(&path) {
                l.head_blob = Some(blob);
            }
        }
    }
    let paths: BTreeSet<String> = scan
        .listed
        .keys()
        .chain(known.files.keys())
        .chain(diff.keys())
        .cloned()
        .collect();
    let stamps = stamps_of(root, &paths);
    let mut run = Compare {
        known,
        listed: std::mem::take(&mut scan.listed),
        diff,
        stamps,
        files: BTreeMap::new(),
        pairs: Vec::new(),
    };
    let mut read = history_read::read_all(root, run.wanted())?;
    let on_disk = |p: &str| matches!(run.stamps.get(p), Some(Stamp::File(..) | Stamp::Unknown));
    let asked: Vec<&str> = paths
        .iter()
        .map(String::as_str)
        .filter(|p| match (run.listed.get(*p), known.files.get(*p)) {
            (Some(l), None) => l.added && !l.untracked && !first,
            (None, Some(f)) => !f.ignored && on_disk(p) && run.head_now(p).is_none(),
            _ => false,
        })
        .collect();
    let ignored = history_git::ignored(root, &asked)?;
    for path in &paths {
        if run.stamps.get(path) == Some(&Stamp::Link) {
            continue;
        }
        if run.listed.contains_key(path) {
            run.listed_path(path, &mut read, &ignored);
        } else {
            run.unlisted_path(path, &ignored);
        }
    }
    let mut changes = run.changes(!first && known.exclude != exclude, |path| {
        touched_since(root, path, known.at)
    });
    let files = std::mem::take(&mut run.files);
    scan.listed = std::mem::take(&mut run.listed);
    let refs = history_git::refs_now(root)?;
    if refs.head != scan.head || refs.branch != scan.branch || git_running(root) {
        return Ok(Outcome::Unsettled);
    }
    let moved = known.head != scan.head || known.branch != scan.branch;
    if let Some(Op::Restore { files, .. }) = &context.op {
        lay_over(root, files, moved, &mut changes);
    }
    let mut next = Known {
        head: scan.head.clone(),
        branch: scan.branch.clone(),
        stash: refs.stash,
        reflog_top: known.reflog_top.clone(),
        exclude,
        at: scan.at,
        files,
    };
    if !first && changes.is_empty() && !moved {
        return Ok(Outcome::Settled(next.into(), None));
    }
    let reflog = history_git::reflog(root);
    let (kind, label) = if moved {
        let label = history_label::moved(known, &scan, &reflog);
        let away = " (while another repository was open)";
        (Kind::Git, label + if context.away { away } else { "" })
    } else if let Some(Op::Restore { label, .. }) = context.op {
        (Kind::Restore, label)
    } else if context.away {
        let label = "Changed while another repository was open";
        (Kind::Away, label.into())
    } else if next.stash != known.stash
        && let Some(label) = history_label::stashed(known, &scan, &history_git::stashes(root))
    {
        (Kind::Git, label.into())
    } else if let Some(op) = &context.op {
        (Kind::Git, history_label::stopped(op, &scan).into())
    } else {
        (Kind::Edit, String::new())
    };
    next.reflog_top = reflog.into_iter().next().map(|e| e.key);
    let draft = Draft {
        kind,
        label,
        changes,
    };
    Ok(Outcome::Settled(next.into(), (!first).then_some(draft)))
}
