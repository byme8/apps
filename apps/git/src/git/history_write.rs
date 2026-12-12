use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use super::cmd::{self, GitError, GitResult};
use super::history::{Content, Data, FileChange, Known, Stamp, Written};
use super::history_check::{Names, Ready, check, inside};
use super::history_read::look;
use super::history_restore::Plan;

#[derive(Default)]
pub struct Report {
    pub done: Vec<Written>,
    pub failed: Vec<String>,
}

fn fill(root: &Path, path: &str, content: &Content, temp: &Path) -> GitResult<()> {
    let mut file = File::options().write(true).create_new(true).open(temp)?;
    let id = match (&content.data, content.ids.first()) {
        (Data::Held(bytes), _) => return Ok(file.write_all(bytes)?),
        (Data::Stored, Some(id)) => id,
        _ => return Err(GitError::new("the content was not kept")),
    };
    let out = cmd::command(root)
        .args(["cat-file", "--filters", &format!("--path={path}"), id])
        .stdout(Stdio::from(file))
        .stderr(Stdio::piped())
        .spawn()?
        .wait_with_output()?;
    if out.status.success() {
        return Ok(());
    }
    Err(GitError::new(cmd::lossy(&out.stderr).trim()))
}

fn only_folders(dir: &Path) -> io::Result<bool> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() || !only_folders(&entry.path())? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn remove_folders(dir: &Path) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        remove_folders(&entry?.path())?;
    }
    fs::remove_dir(dir)
}

#[cfg(unix)]
fn permit(root: &Path, path: &str, mode: Option<u32>, temp: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(old) = fs::symlink_metadata(root.join(path))
        && old.is_file()
    {
        return fs::set_permissions(temp, old.permissions());
    }
    if let Some(mode) = mode {
        return fs::set_permissions(temp, fs::Permissions::from_mode(mode));
    }
    let args = ["--literal-pathspecs", "ls-files", "-s", "--", path];
    if cmd::text(root, &args).is_ok_and(|t| t.starts_with("100755")) {
        let mode = fs::metadata(temp)?.permissions().mode();
        let run = (mode & 0o444) >> 2;
        fs::set_permissions(temp, fs::Permissions::from_mode(mode | run))?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn permit(_: &Path, _: &str, _: Option<u32>, _: &Path) -> io::Result<()> {
    Ok(())
}

fn steady(root: &Path, path: &str, stamp: Stamp) -> GitResult<()> {
    if inside(root, path) && look(root, path).same(stamp) {
        return Ok(());
    }
    Err(GitError::new("the file changed meanwhile"))
}

fn place(root: &Path, path: &str, content: &Content, stamp: Stamp, temp: &Path) -> GitResult<()> {
    fill(root, path, content, temp)?;
    File::options().write(true).open(temp)?.sync_all()?;
    permit(root, path, content.mode, temp)?;
    let target = root.join(path);
    steady(root, path, stamp)?;
    if target.is_dir() {
        if !only_folders(&target)? {
            return Err(GitError::new("a folder with files is in its place"));
        }
        remove_folders(&target)?;
    }
    Ok(fs::rename(temp, &target)?)
}

fn write(root: &Path, path: &str, content: &Content, stamp: Stamp, n: usize) -> GitResult<()> {
    if !inside(root, path) {
        return Err(GitError::new("the path leaves the repository"));
    }
    let target = root.join(path);
    let dir = target.parent().unwrap_or(root);
    fs::create_dir_all(dir)?;
    let temp: PathBuf = dir.join(format!(".nobs-{}-{n}.tmp", std::process::id()));
    let placed = place(root, path, content, stamp, &temp);
    if placed.is_err() {
        let _ = fs::remove_file(&temp);
    }
    placed
}

fn delete(root: &Path, path: &str, stamp: Stamp) -> GitResult<()> {
    steady(root, path, stamp)?;
    if stamp == Stamp::Nothing {
        return Ok(());
    }
    Ok(fs::remove_file(root.join(path))?)
}

fn replaced_by<'a>(root: &Path, plan: &'a Plan) -> HashMap<String, &'a str> {
    let mut names = Names::default();
    plan.writes
        .iter()
        .filter(|(p, _)| look(root, p) != Stamp::Nothing && !names.exact(root, p))
        .map(|(p, _)| (p.to_lowercase(), p.as_str()))
        .collect()
}

pub fn apply(root: &Path, plan: &Plan, known: &Known) -> GitResult<Report> {
    let mut ready = check(root, plan, known)?;
    let replaced = replaced_by(root, plan);
    let mut report = Report::default();
    let mut finish = |path: &str, after: Content, ready: Ready, ok: bool| {
        if !ok {
            return report.failed.push(path.to_string());
        }
        let change = FileChange {
            path: path.to_string(),
            before: ready.before,
            after,
        };
        let stamp = look(root, path);
        report.done.push(Written { change, stamp });
    };
    let mut refused: Vec<String> = Vec::new();
    let mut tied: HashMap<&str, Vec<(&str, Ready)>> = HashMap::new();
    for path in &plan.deletes {
        let Some(found) = ready.remove(path) else {
            refused.push(path.clone());
            continue;
        };
        if let Some(write) = replaced.get(&path.to_lowercase()) {
            tied.entry(write).or_default().push((path, found));
            continue;
        }
        let ok = !found.other_case && delete(root, path, found.stamp).is_ok();
        finish(path, Content::absent(), found, ok);
    }
    let attributes = |p: &str| p == ".gitattributes" || p.ends_with("/.gitattributes");
    let (first, rest): (Vec<_>, Vec<_>) = plan.writes.iter().partition(|(p, _)| attributes(p));
    for (n, (path, content)) in first.into_iter().chain(rest).enumerate() {
        let found = ready.remove(path);
        let ok = found
            .as_ref()
            .is_some_and(|f| write(root, path, content, f.stamp, n).is_ok());
        match found {
            Some(found) => finish(path, content.clone(), found, ok),
            None => refused.push(path.clone()),
        }
        for (path, found) in tied.remove(path.as_str()).into_iter().flatten() {
            finish(path, Content::absent(), found, ok);
        }
    }
    report.failed.extend(refused);
    report.failed.sort();
    Ok(report)
}
