use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::cmd::{self, GitError, GitResult};
use super::history_scan::{present, recorded_mode};

const REFLOG_READ: &str = "50";
const PATHS_PER_CALL: usize = 100;
const FIELD: char = '\u{1f}';

pub type Sides = (Option<String>, Option<String>);

fn tree(repo: &Path, rev: &str, paths: &[&str]) -> GitResult<BTreeMap<String, String>> {
    let mut args = vec!["--literal-pathspecs", "ls-tree", "-r", "-z", rev];
    if !paths.is_empty() {
        args.push("--");
        args.extend(paths);
    }
    let out = cmd::output(repo, &args)?;
    let mut blobs = BTreeMap::new();
    for record in cmd::split_nul(&out).into_iter().map(cmd::lossy) {
        let Some((info, path)) = record.split_once('\t') else {
            continue;
        };
        let fields: Vec<&str> = info.split(' ').collect();
        if let [mode, "blob", id] = fields.as_slice()
            && recorded_mode(mode)
        {
            blobs.insert(path.to_string(), id.to_string());
        }
    }
    Ok(blobs)
}

pub fn blobs_at(repo: &Path, rev: &str, paths: &[&str]) -> GitResult<BTreeMap<String, String>> {
    let mut blobs = BTreeMap::new();
    for part in paths.chunks(PATHS_PER_CALL) {
        blobs.extend(tree(repo, rev, part)?);
    }
    Ok(blobs)
}

pub fn diff(
    repo: &Path,
    old: Option<&str>,
    new: Option<&str>,
) -> GitResult<BTreeMap<String, Sides>> {
    let (old, new) = match (old, new) {
        (Some(old), Some(new)) => (old, new),
        (None, None) => return Ok(BTreeMap::new()),
        (Some(old), None) => {
            let all = tree(repo, old, &[])?;
            return Ok(all
                .into_iter()
                .map(|(p, id)| (p, (Some(id), None)))
                .collect());
        }
        (None, Some(new)) => {
            let all = tree(repo, new, &[])?;
            return Ok(all
                .into_iter()
                .map(|(p, id)| (p, (None, Some(id))))
                .collect());
        }
    };
    let out = cmd::output(
        repo,
        &["diff-tree", "-r", "-z", "--no-renames", old, new, "--"],
    )?;
    let mut records = cmd::split_nul(&out).into_iter().map(cmd::lossy);
    let mut sides = BTreeMap::new();
    while let (Some(info), Some(path)) = (records.next(), records.next()) {
        let fields: Vec<&str> = info.trim_start_matches(':').split(' ').collect();
        if let [old_mode, new_mode, old_id, new_id, ..] = fields.as_slice()
            && recorded_mode(old_mode)
            && recorded_mode(new_mode)
        {
            sides.insert(path, (present(old_id), present(new_id)));
        }
    }
    Ok(sides)
}

pub fn ignored(repo: &Path, paths: &[&str]) -> GitResult<BTreeSet<String>> {
    if paths.is_empty() {
        return Ok(BTreeSet::new());
    }
    let mut c = cmd::command(repo);
    c.args(["check-ignore", "--no-index", "--stdin", "-z"]);
    let out = cmd::output_piped(c, paths.join("\0").as_bytes())?;
    match out.status.code() {
        Some(0 | 1) => Ok(cmd::split_nul(&out.stdout)
            .into_iter()
            .map(cmd::lossy)
            .collect()),
        Some(128) if paths.len() > 1 => {
            let (left, right) = paths.split_at(paths.len() / 2);
            let mut found = ignored(repo, left)?;
            found.extend(ignored(repo, right)?);
            Ok(found)
        }
        Some(128) if cmd::lossy(&out.stderr).contains(paths[0]) => {
            Ok(BTreeSet::from([paths[0].to_string()]))
        }
        _ => Err(GitError::new(cmd::lossy(&out.stderr).trim())),
    }
}

pub struct Refs {
    pub head: Option<String>,
    pub branch: Option<String>,
    pub stash: Option<String>,
}

pub fn refs_now(repo: &Path) -> GitResult<Refs> {
    let (_, out) = cmd::output_codes(repo, &["rev-parse", "HEAD", "refs/stash"], &[0, 128])?;
    let out = cmd::lossy(&out);
    let mut ids = out
        .lines()
        .map(|l| Some(l.to_string()).filter(|l| l.bytes().all(|b| b.is_ascii_hexdigit())));
    let (_, branch) = cmd::output_codes(repo, &["symbolic-ref", "-q", "HEAD"], &[0, 1])?;
    let branch = cmd::lossy(&branch);
    let branch = branch.trim();
    Ok(Refs {
        head: ids.next().flatten(),
        stash: ids.next().flatten(),
        branch: (!branch.is_empty())
            .then(|| branch.strip_prefix("refs/heads/").unwrap_or(branch).into()),
    })
}

pub struct Reflog {
    pub key: String,
    pub hash: String,
    pub text: String,
}

pub fn reflog(repo: &Path) -> Vec<Reflog> {
    let args = [
        "log",
        "-g",
        "-z",
        "--date=unix",
        "--format=%H%x1f%gd%x1f%gs",
        "-n",
        REFLOG_READ,
        "HEAD",
        "--",
    ];
    let out = cmd::output(repo, &args).unwrap_or_default();
    cmd::split_nul(&out)
        .into_iter()
        .map(cmd::lossy)
        .filter_map(|key| {
            let mut fields = key.splitn(3, FIELD);
            let hash = fields.next()?.to_string();
            let text = fields.nth(1)?.to_string();
            Some(Reflog { key, hash, text })
        })
        .collect()
}

pub struct Stash {
    pub id: String,
    pub parent: String,
    pub text: String,
}

pub fn stashes(repo: &Path) -> Vec<Stash> {
    let args = [
        "log",
        "-g",
        "-z",
        "--format=%H%x1f%P%x1f%gs",
        "refs/stash",
        "--",
    ];
    let out = cmd::output(repo, &args).unwrap_or_default();
    cmd::split_nul(&out)
        .into_iter()
        .map(cmd::lossy)
        .filter_map(|record| {
            let mut fields = record.splitn(3, FIELD);
            let id = fields.next()?.to_string();
            let parent = fields.next()?.split(' ').next()?.to_string();
            let text = fields.next()?.to_string();
            Some(Stash { id, parent, text })
        })
        .collect()
}
