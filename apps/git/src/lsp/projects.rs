use std::collections::BTreeMap;
use std::path::Path;

use super::ServerKind;
use crate::git::file_list::work_tree_files;

const SKIP: &[&str] = &["node_modules", "bin", "obj", "target"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub path: String,
    pub name: String,
    pub folder: String,
}

#[derive(Clone, Debug)]
pub struct Choices {
    pub kind: ServerKind,
    pub items: Vec<Choice>,
    pub default: Option<String>,
}

impl Choices {
    pub fn find(&self, path: &str) -> Option<&Choice> {
        self.items.iter().find(|c| c.path == path)
    }

    pub fn ambiguous(&self, choice: &Choice) -> bool {
        self.items.iter().filter(|c| c.name == choice.name).count() > 1
    }
}

pub fn all_label(kind: ServerKind) -> &'static str {
    match kind {
        ServerKind::Rust => "All crates",
        ServerKind::TypeScript => "All packages",
        ServerKind::CSharp => "Default",
    }
}

fn skipped(file: &str) -> bool {
    file.split('/')
        .rev()
        .skip(1)
        .any(|dir| SKIP.contains(&dir) || dir.starts_with('.'))
}

fn split(file: &str) -> (&str, &str) {
    file.rsplit_once('/').unwrap_or(("", file))
}

fn is_solution(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".sln") || lower.ends_with(".slnx")
}

fn file_choice(file: &str) -> Choice {
    let (folder, name) = split(file);
    Choice {
        path: file.to_owned(),
        name: name.to_owned(),
        folder: folder.to_owned(),
    }
}

fn inside(folder: &str, parent: &str) -> bool {
    parent.is_empty() || Path::new(folder).starts_with(parent)
}

pub fn discover(root: &Path) -> Result<Vec<Choices>, String> {
    let files = work_tree_files(root).map_err(|e| e.to_string())?;
    Ok(from_files(root, &files))
}

pub fn from_files(root: &Path, files: &[String]) -> Vec<Choices> {
    let mut solutions: Vec<String> = Vec::new();
    let mut manifests: Vec<&str> = Vec::new();
    let mut packages: BTreeMap<&str, &str> = BTreeMap::new();
    for file in files.iter().filter(|f| !skipped(f)) {
        let (folder, name) = split(file);
        if is_solution(name) {
            solutions.push(file.clone());
        } else if name == "Cargo.toml" {
            manifests.push(file);
        } else if name == "package.json" || name == "tsconfig.json" {
            let known = packages.entry(folder).or_insert(name);
            if name == "package.json" {
                *known = name;
            }
        }
    }
    for loose in loose_solutions(root) {
        if !solutions.contains(&loose) {
            solutions.push(loose);
        }
    }
    let (csharp, default) = solution_choices(root, solutions);
    let typescript = packages
        .into_iter()
        .map(|(folder, name)| Choice {
            path: folder.to_owned(),
            name: name.to_owned(),
            folder: folder.to_owned(),
        })
        .collect();
    let lists = [
        (ServerKind::Rust, cargo_choices(root, &manifests), None),
        (ServerKind::TypeScript, typescript, None),
        (ServerKind::CSharp, csharp, default),
    ];
    lists
        .into_iter()
        .filter(|(_, items, _)| !items.is_empty())
        .map(|(kind, items, default)| Choices {
            kind,
            items,
            default,
        })
        .collect()
}

fn solution_choices(root: &Path, mut solutions: Vec<String>) -> (Vec<Choice>, Option<String>) {
    solutions.sort();
    let counted: Vec<(String, usize)> = solutions
        .into_iter()
        .map(|path| {
            let text = std::fs::read_to_string(root.join(&path)).unwrap_or_default();
            let projects = text.to_ascii_lowercase().matches(".csproj\"").count();
            (path, projects)
        })
        .filter(|(_, projects)| *projects > 0)
        .collect();
    let depth = |path: &str| path.matches('/').count();
    let default = counted
        .iter()
        .min_by(|(a, an), (b, bn)| depth(a).cmp(&depth(b)).then(bn.cmp(an)).then(a.cmp(b)))
        .map(|(path, _)| path.clone());
    let choices = counted.iter().map(|(path, _)| file_choice(path)).collect();
    (choices, default)
}

fn cargo_choices(root: &Path, manifests: &[&str]) -> Vec<Choice> {
    let is_workspace = |file: &str| {
        std::fs::read_to_string(root.join(file))
            .is_ok_and(|text| text.lines().any(|l| l.trim() == "[workspace]"))
    };
    let workspaces: Vec<&str> = manifests
        .iter()
        .copied()
        .filter(|f| is_workspace(f))
        .collect();
    let member = |file: &str| {
        let folder = split(file).0;
        workspaces
            .iter()
            .any(|w| *w != file && inside(folder, split(w).0))
    };
    manifests
        .iter()
        .filter(|f| !member(f))
        .map(|f| file_choice(f))
        .collect()
}

fn loose_solutions(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| is_solution(name))
        .collect()
}

pub fn default_solution(root: &Path) -> Option<String> {
    let all = discover(root).ok()?;
    let csharp = all.into_iter().find(|c| c.kind == ServerKind::CSharp)?;
    Some(root.join(csharp.default?).to_string_lossy().into_owned())
}
