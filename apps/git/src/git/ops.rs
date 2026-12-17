use std::path::Path;

use super::cmd::{self, GitError, GitResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CherryPick {
    Applied,
    Conflicted(Vec<String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PullMode {
    FastForward,
    Rebase,
    Merge,
}

fn run(repo: &Path, args: &[&str]) -> GitResult<()> {
    cmd::output(repo, args).map(|_| ())
}

fn lines(repo: &Path, args: &[&str]) -> GitResult<Vec<String>> {
    Ok(cmd::text(repo, args)?
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect())
}

fn local_exists(repo: &Path, name: &str) -> GitResult<bool> {
    let full = format!("refs/heads/{name}");
    let (code, _) = cmd::output_codes(repo, &["show-ref", "--verify", "--quiet", &full], &[0, 1])?;
    Ok(code == 0)
}

pub fn checkout_branch(repo: &Path, name: &str) -> GitResult<()> {
    run(repo, &["switch", "--end-of-options", name])
}

pub fn checkout_remote(repo: &Path, remote_ref: &str) -> GitResult<()> {
    let local = remote_ref.split_once('/').map_or(remote_ref, |(_, b)| b);
    if local_exists(repo, local)? {
        return checkout_branch(repo, local);
    }
    run(repo, &["switch", "--track", "--end-of-options", remote_ref])
}

pub fn checkout_detached(repo: &Path, hash: &str) -> GitResult<()> {
    run(repo, &["switch", "--detach", "--end-of-options", hash])
}

fn unmerged_paths(repo: &Path) -> GitResult<Vec<String>> {
    let out = cmd::output(repo, &["diff", "--name-only", "--diff-filter=U", "-z"])?;
    Ok(cmd::split_nul(&out).into_iter().map(cmd::lossy).collect())
}

pub fn cherry_pick(repo: &Path, hash: &str) -> GitResult<CherryPick> {
    let out = cmd::command(repo)
        .args(["cherry-pick", "--end-of-options", hash])
        .output()?;
    if out.status.success() {
        return Ok(CherryPick::Applied);
    }
    let paths = unmerged_paths(repo).unwrap_or_default();
    if paths.is_empty() && !cherry_pick_in_progress(repo) {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(GitError::new(stderr));
    }
    Ok(CherryPick::Conflicted(paths))
}

fn cherry_pick_in_progress(repo: &Path) -> bool {
    let args = ["rev-parse", "-q", "--verify", "CHERRY_PICK_HEAD"];
    matches!(cmd::output_codes(repo, &args, &[0, 1]), Ok((0, _)))
}

pub fn cherry_pick_abort(repo: &Path) -> GitResult<()> {
    run(repo, &["cherry-pick", "--abort"])
}

pub fn pull(repo: &Path, mode: PullMode) -> GitResult<()> {
    let flags: &[&str] = match mode {
        PullMode::FastForward => &["--ff-only"],
        PullMode::Rebase => &["--rebase"],
        PullMode::Merge => &["--no-rebase", "--no-ff", "--no-edit"],
    };
    let mut args = vec!["pull"];
    args.extend_from_slice(flags);
    match run(repo, &args) {
        Err(e) if mode == PullMode::FastForward && diverged(&e.message) => Err(GitError::new(
            "The local and remote branches have diverged; cannot fast-forward. Pull with rebase or merge instead.",
        )),
        other => other,
    }
}

fn head(repo: &Path) -> Option<String> {
    let text = cmd::text(repo, &["rev-parse", "HEAD"]).ok()?;
    Some(text.trim().to_string()).filter(|h| !h.is_empty())
}

pub fn pull_range(repo: &Path, mode: PullMode) -> GitResult<Option<(String, String)>> {
    let before = head(repo);
    pull(repo, mode)?;
    let after = head(repo);
    Ok(before.zip(after).filter(|(a, b)| a != b))
}

fn diverged(message: &str) -> bool {
    let m = message.to_lowercase();
    m.contains("not possible to fast-forward") || m.contains("diverg")
}

fn remote_for_new_upstream(repo: &Path) -> GitResult<String> {
    let remotes = lines(repo, &["remote"])?;
    if remotes.iter().any(|r| r == "origin") {
        return Ok("origin".into());
    }
    remotes
        .into_iter()
        .next()
        .ok_or_else(|| GitError::new("This repository has no remote to push to."))
}

fn upstream_remote(repo: &Path, branch: &str) -> GitResult<String> {
    let key = format!("branch.{branch}.remote");
    let (code, out) = cmd::output_codes(repo, &["config", "--get", &key], &[0, 1])?;
    let configured = cmd::lossy(&out).trim().to_string();
    if code == 0 && !configured.is_empty() && configured != "." {
        return Ok(configured);
    }
    remote_for_new_upstream(repo)
}

fn upstream_ref(repo: &Path, branch: &str) -> GitResult<String> {
    let key = format!("branch.{branch}.merge");
    let (code, out) = cmd::output_codes(repo, &["config", "--get", &key], &[0, 1])?;
    let merge = cmd::lossy(&out).trim().to_string();
    if code == 0 && merge.starts_with("refs/") {
        return Ok(merge);
    }
    Ok(format!("refs/heads/{branch}"))
}

pub fn push(repo: &Path, branch: &str, has_upstream: bool) -> GitResult<()> {
    let local = format!("refs/heads/{branch}");
    if has_upstream {
        let remote = upstream_remote(repo, branch)?;
        let spec = format!("{local}:{}", upstream_ref(repo, branch)?);
        return run(repo, &["push", "--end-of-options", &remote, &spec]);
    }
    let remote = remote_for_new_upstream(repo)?;
    let spec = format!("{local}:{local}");
    run(repo, &["push", "-u", "--end-of-options", &remote, &spec])
}

pub fn fetch_prune(repo: &Path) -> GitResult<()> {
    run(repo, &["fetch", "--all", "--prune"])
}

pub fn gone_merged(repo: &Path) -> GitResult<Vec<String>> {
    let tracked = lines(
        repo,
        &[
            "for-each-ref",
            "--format=%(refname:short)%09%(upstream:track)",
            "refs/heads",
        ],
    )?;
    let gone: Vec<String> = tracked
        .iter()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(_, track)| track.trim() == "[gone]")
        .map(|(name, _)| name.to_string())
        .collect();
    if gone.is_empty() {
        return Ok(gone);
    }
    let current = cmd::text(repo, &["branch", "--show-current"])?
        .trim()
        .to_string();
    let merged = lines(
        repo,
        &["branch", "--merged", "HEAD", "--format=%(refname:short)"],
    )?;
    Ok(gone
        .into_iter()
        .filter(|b| *b != current && merged.contains(b))
        .collect())
}

pub fn delete_local(repo: &Path, name: &str, force: bool) -> GitResult<()> {
    let flag = if force { "-D" } else { "-d" };
    run(repo, &["branch", flag, "--end-of-options", name])
}

pub fn is_unmerged_error(error: &GitError) -> bool {
    error.message.contains("not fully merged")
}

pub fn delete_remote(repo: &Path, remote: &str, branch: &str) -> GitResult<()> {
    run(
        repo,
        &["push", "--delete", "--end-of-options", remote, branch],
    )
}
