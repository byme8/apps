use std::collections::HashMap;
use std::path::Path;

use super::cmd::{self, GitResult};
use super::flow::{self, Flow, matches};
use super::merge;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub from: String,
    pub to: String,
    pub commits_brought: u32,
    pub ff_possible: bool,
    pub conflicts: Vec<String>,
}

pub fn order(flow: &Flow, locals: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (pattern, _) in &flow.rules {
        let mut found: Vec<String> = locals
            .iter()
            .filter(|b| matches(pattern, b) && !out.contains(b))
            .cloned()
            .collect();
        found.sort();
        out.extend(found);
    }
    for edge in flow.edges() {
        for b in flow::expand(&edge.to, locals) {
            if !out.contains(&b) {
                out.push(b);
            }
        }
    }
    out
}

fn rev(repo: &Path, name: &str) -> GitResult<String> {
    let spec = format!("refs/heads/{name}^{{commit}}");
    Ok(
        cmd::text(repo, &["rev-parse", "--verify", "--end-of-options", &spec])?
            .trim()
            .to_string(),
    )
}

pub fn is_ancestor(repo: &Path, a: &str, b: &str) -> GitResult<bool> {
    let args = ["merge-base", "--is-ancestor", "--end-of-options", a, b];
    Ok(cmd::output_codes(repo, &args, &[0, 1])?.0 == 0)
}

pub fn merge_tree(repo: &Path, to: &str, from: &str) -> GitResult<Option<String>> {
    let args = [
        "merge-tree",
        "--write-tree",
        "-z",
        "--end-of-options",
        to,
        from,
    ];
    let (code, out) = cmd::output_codes(repo, &args, &[0, 1])?;
    if code == 1 {
        return Ok(None);
    }
    let tree = cmd::split_nul(&out).first().map(|t| cmd::lossy(t));
    Ok(tree.map(|t| t.trim().to_string()))
}

pub fn merge_message(from: &str, to: &str) -> String {
    format!("Merge branch '{from}' into {to}")
}

pub fn commit_merge(
    repo: &Path,
    tree: &str,
    to: &str,
    from: &str,
    message: &str,
) -> GitResult<String> {
    let args = ["commit-tree", tree, "-p", to, "-p", from, "-m", message];
    Ok(cmd::text(repo, &args)?.trim().to_string())
}

fn conflict_paths(repo: &Path, to: &str, from: &str) -> GitResult<Vec<String>> {
    let mut paths: Vec<String> = merge::predict(repo, to, from)?
        .conflicts
        .into_iter()
        .map(|c| c.path)
        .collect();
    paths.dedup();
    Ok(paths)
}

pub fn plan_pairs(repo: &Path, pairs: &[(String, String)]) -> GitResult<Vec<Step>> {
    let mut sim: HashMap<String, String> = HashMap::new();
    let mut steps = Vec::new();
    for (from, to) in pairs {
        let from_oid = match sim.get(from) {
            Some(oid) => oid.clone(),
            None => rev(repo, from)?,
        };
        let to_oid = rev(repo, to)?;
        let commits_brought = flow::count(repo, &from_oid, &to_oid)?;
        let ff_possible = commits_brought > 0 && is_ancestor(repo, &to_oid, &from_oid)?;
        let mut conflicts = Vec::new();
        let after = if commits_brought == 0 {
            to_oid
        } else if ff_possible {
            from_oid
        } else {
            match merge_tree(repo, &to_oid, &from_oid)? {
                Some(tree) => {
                    commit_merge(repo, &tree, &to_oid, &from_oid, &merge_message(from, to))
                        .unwrap_or(to_oid)
                }
                None => {
                    conflicts = conflict_paths(repo, &to_oid, &from_oid)?;
                    to_oid
                }
            }
        };
        sim.insert(to.clone(), after);
        steps.push(Step {
            from: from.clone(),
            to: to.clone(),
            commits_brought,
            ff_possible,
            conflicts,
        });
    }
    Ok(steps)
}

pub fn plan(repo: &Path, flow: &Flow, start: &str) -> GitResult<Vec<Step>> {
    let locals = flow::local_branches(repo)?;
    plan_pairs(repo, &flow.walk(start, &locals))
}
