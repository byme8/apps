use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[cfg(windows)]
const SUFFIXES: &[&str] = &[".exe", ".cmd", ".bat", ""];
#[cfg(not(windows))]
const SUFFIXES: &[&str] = &[""];

#[cfg(windows)]
const HOME_VAR: &str = "USERPROFILE";
#[cfg(not(windows))]
const HOME_VAR: &str = "HOME";

const HOME_DIRS: &[&str] = &[
    ".dotnet/tools",
    ".dotnet",
    ".cargo/bin",
    ".npm-global/bin",
    ".bun/bin",
    ".volta/bin",
    ".local/bin",
];

#[cfg(windows)]
fn system_dirs() -> Vec<PathBuf> {
    [
        ("APPDATA", "npm"),
        ("ProgramFiles", "dotnet"),
        ("ProgramFiles", "nodejs"),
    ]
    .into_iter()
    .filter_map(|(var, rel)| std::env::var_os(var).map(|base| PathBuf::from(base).join(rel)))
    .collect()
}

#[cfg(not(windows))]
fn system_dirs() -> Vec<PathBuf> {
    [
        "/opt/homebrew/bin",
        "/usr/local/bin",
        "/usr/local/share/dotnet",
        "/usr/share/dotnet",
        "/usr/bin",
    ]
    .into_iter()
    .map(PathBuf::from)
    .collect()
}

pub fn search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    let home = std::env::var_os(HOME_VAR).map(PathBuf::from);
    let usual = home
        .iter()
        .flat_map(|home| HOME_DIRS.iter().map(move |rel| home.join(rel)))
        .chain(system_dirs());
    for dir in usual {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    dirs
}

pub fn in_dirs(dirs: &[PathBuf], name: &str) -> Option<PathBuf> {
    dirs.iter().find_map(|dir| {
        SUFFIXES
            .iter()
            .map(|suffix| dir.join(format!("{name}{suffix}")))
            .find(|candidate| candidate.is_file())
    })
}

pub fn child_path(dirs: &[PathBuf], program: &Path) -> Option<OsString> {
    let own = program.parent().map(Path::to_path_buf);
    std::env::join_paths(own.into_iter().chain(dirs.iter().cloned())).ok()
}

pub fn dotnet_root(dirs: &[PathBuf]) -> Option<PathBuf> {
    if std::env::var_os("DOTNET_ROOT").is_some() {
        return None;
    }
    let dotnet = std::fs::canonicalize(in_dirs(dirs, "dotnet")?).ok()?;
    dotnet.parent().map(Path::to_path_buf)
}

pub fn global_tsserver(dirs: &[PathBuf], program: &Path) -> Option<PathBuf> {
    const TSSERVER: &str = "typescript/lib/tsserver.js";
    let real = std::fs::canonicalize(program).unwrap_or_else(|_| program.to_path_buf());
    let beside_server = real
        .ancestors()
        .filter(|dir| dir.file_name().is_some_and(|n| n == "node_modules"))
        .map(|dir| dir.join(TSSERVER))
        .collect::<Vec<_>>();
    let global = dirs.iter().flat_map(|dir| {
        let prefix = dir
            .parent()
            .map(|p| p.join("lib/node_modules").join(TSSERVER));
        prefix
            .into_iter()
            .chain([dir.join("node_modules").join(TSSERVER)])
    });
    beside_server
        .into_iter()
        .chain(global)
        .find(|p| p.is_file())
}

pub fn solution(root: &Path) -> Option<String> {
    const SKIP: &[&str] = &["node_modules", "bin", "obj", "target"];
    let is_solution = |p: &Path| {
        p.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("sln") || e.eq_ignore_ascii_case("slnx"))
    };
    let mut level = vec![root.to_path_buf()];
    for depth in 0..4 {
        let mut found = Vec::new();
        let mut next = Vec::new();
        for dir in &level {
            let Ok(entries) = std::fs::read_dir(dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                match entry.file_type() {
                    Ok(t) if t.is_file() && is_solution(&path) => found.push(path),
                    Ok(t)
                        if t.is_dir()
                            && !name.starts_with('.')
                            && !SKIP.contains(&name.as_str()) =>
                    {
                        next.push(path)
                    }
                    _ => {}
                }
            }
        }
        if !found.is_empty() {
            if depth == 0 {
                return None;
            }
            found.sort();
            let rel = found[0].strip_prefix(root).ok()?;
            return Some(rel.to_string_lossy().into_owned());
        }
        level = next;
    }
    None
}
