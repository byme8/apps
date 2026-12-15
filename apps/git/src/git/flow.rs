use std::fmt;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::{Deserializer, MapAccess, Visitor};

use super::cmd::{self, GitResult};

pub const FILE_NAME: &str = ".branchflow.yml";

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    #[serde(default)]
    pub into: Vec<String>,
    #[serde(default)]
    pub can_merge_into: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Flow {
    pub rules: Vec<(String, Rule)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub auto: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Doc {
    #[serde(deserialize_with = "ordered")]
    branches: Vec<(String, Rule)>,
}

struct Ordered;

impl<'de> Visitor<'de> for Ordered {
    type Value = Vec<(String, Rule)>;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a map from branch name or pattern to its rule")
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(Vec::new())
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut out = Vec::new();
        while let Some((name, rule)) = map.next_entry::<String, Option<Rule>>()? {
            out.push((name, rule.unwrap_or_default()));
        }
        Ok(out)
    }
}

fn ordered<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<(String, Rule)>, D::Error> {
    d.deserialize_any(Ordered)
}

pub fn parse(text: &str) -> Result<Flow, String> {
    let doc: Doc = serde_yaml_ng::from_str(text).map_err(|e| {
        let at = e.location().map(|l| format!("line {}: ", l.line()));
        let message = e.to_string();
        let message = message
            .split(" at line ")
            .next()
            .unwrap_or(&message)
            .to_string();
        format!("{FILE_NAME}, {}{message}", at.unwrap_or_default())
    })?;
    let flow = Flow {
        rules: doc.branches,
    };
    for (name, rule) in &flow.rules {
        for target in rule.into.iter().chain(&rule.can_merge_into) {
            if target == name && !name.contains('*') {
                return Err(format!("{FILE_NAME}: {name} cannot merge into itself"));
            }
        }
    }
    Ok(flow)
}

pub fn path(repo: &Path) -> PathBuf {
    repo.join(FILE_NAME)
}

pub fn load(repo: &Path) -> Result<Option<Flow>, String> {
    match std::fs::read_to_string(path(repo)) {
        Ok(text) => parse(&text).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{FILE_NAME}: {e}")),
    }
}

pub fn matches(pattern: &str, name: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == name,
        Some((head, rest)) => {
            let Some(tail) = name.strip_prefix(head) else {
                return false;
            };
            (0..=tail.len())
                .filter(|&i| tail.is_char_boundary(i))
                .any(|i| matches(rest, &tail[i..]))
        }
    }
}

pub fn expand(pattern: &str, locals: &[String]) -> Vec<String> {
    locals
        .iter()
        .filter(|b| matches(pattern, b))
        .cloned()
        .collect()
}

impl Flow {
    pub fn edges(&self) -> Vec<Edge> {
        let mut out = Vec::new();
        for (from, rule) in &self.rules {
            for (targets, auto) in [(&rule.into, true), (&rule.can_merge_into, false)] {
                out.extend(targets.iter().map(|to| Edge {
                    from: from.clone(),
                    to: to.clone(),
                    auto,
                }));
            }
        }
        out
    }

    pub fn contains(&self, branch: &str) -> bool {
        self.edges()
            .iter()
            .any(|e| matches(&e.from, branch) || matches(&e.to, branch))
    }

    pub fn targets(&self, branch: &str, locals: &[String], auto: bool) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for edge in self.edges().into_iter().filter(|e| e.auto == auto) {
            if !matches(&edge.from, branch) {
                continue;
            }
            for to in expand(&edge.to, locals) {
                if to != branch && !out.contains(&to) {
                    out.push(to);
                }
            }
        }
        out
    }

    pub fn walk(&self, start: &str, locals: &[String]) -> Vec<(String, String)> {
        let mut seen = vec![start.to_string()];
        let mut queue = std::collections::VecDeque::from([start.to_string()]);
        let mut out = Vec::new();
        while let Some(from) = queue.pop_front() {
            for to in self.targets(&from, locals, true) {
                if seen.contains(&to) {
                    continue;
                }
                seen.push(to.clone());
                out.push((from.clone(), to.clone()));
                queue.push_back(to);
            }
        }
        out
    }
}

pub fn local_branches(repo: &Path) -> GitResult<Vec<String>> {
    Ok(cmd::text(
        repo,
        &["for-each-ref", "--format=%(refname:short)", "refs/heads"],
    )?
    .lines()
    .map(str::trim)
    .filter(|l| !l.is_empty())
    .map(str::to_string)
    .collect())
}

pub fn count(repo: &Path, from: &str, to: &str) -> GitResult<u32> {
    let range = format!("{to}..{from}");
    let out = cmd::text(repo, &["rev-list", "--count", "--end-of-options", &range])?;
    Ok(out.trim().parse().unwrap_or(0))
}

pub fn behind(repo: &Path, flow: &Flow, locals: &[String]) -> Vec<(String, String, u32)> {
    let mut out: Vec<(String, String, u32)> = Vec::new();
    for from in locals {
        for to in flow.targets(from, locals, true) {
            let full = |b: &str| format!("refs/heads/{b}");
            let n = count(repo, &full(from), &full(&to)).unwrap_or(0);
            if n == 0 {
                continue;
            }
            match out.iter_mut().find(|e| e.0 == to) {
                Some(e) if e.2 >= n => {}
                Some(e) => *e = (to, from.clone(), n),
                None => out.push((to, from.clone(), n)),
            }
        }
    }
    out
}

pub fn template(locals: &[String]) -> String {
    let has = |b: &str| locals.iter().any(|l| l == b);
    let main = ["master", "main"]
        .into_iter()
        .find(|b| has(b))
        .unwrap_or("master");
    let release = ["release", "releases/*", "release/*"]
        .into_iter()
        .find(|p| locals.iter().any(|l| matches(p, l)))
        .unwrap_or("release");
    let develop = ["develop", "dev", "development"]
        .into_iter()
        .find(|b| has(b))
        .unwrap_or("develop");
    let epic = ["epic/*", "epics/*", "feature/*"]
        .into_iter()
        .find(|p| locals.iter().any(|l| matches(p, l)))
        .unwrap_or("epic/*");
    format!(
        "# Branch flow for NoBS Git. `into` edges are followed by Propagate;\n\
         # `can_merge_into` edges are offered in the branch menu only.\n\
         branches:\n  {release}:\n    into: [{main}]\n  {main}:\n    into: [{develop}]\n  \
         {develop}:\n    into: ['{epic}']\n  '{epic}':\n    can_merge_into: [{release}, '{epic}']\n"
    )
    .replace("  releases/*:", "  'releases/*':")
    .replace("  release/*:", "  'release/*':")
}

pub fn create(repo: &Path, locals: &[String]) -> Result<PathBuf, String> {
    let file = path(repo);
    if file.exists() {
        return Err(format!("{FILE_NAME} already exists."));
    }
    std::fs::write(&file, template(locals)).map_err(|e| format!("{FILE_NAME}: {e}"))?;
    Ok(file)
}
