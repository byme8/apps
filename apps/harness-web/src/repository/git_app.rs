use std::path::{Path, PathBuf};
use std::process::Stdio;

use crate::process;

#[cfg(all(test, unix))]
mod tests;

const PROGRAM: &str = "agit";
#[cfg(target_os = "macos")]
const IN_BUNDLE: &str = "Git.app/Contents/MacOS";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitApp {
    program: PathBuf,
    root: PathBuf,
    first_change: Option<String>,
}

#[cfg(target_os = "macos")]
fn installed() -> Vec<PathBuf> {
    let own = std::env::home_dir().map(|home| home.join("Applications"));
    [Some(PathBuf::from("/Applications")), own]
        .into_iter()
        .flatten()
        .map(|folder| folder.join(IN_BUNDLE))
        .collect()
}

#[cfg(windows)]
fn installed() -> Vec<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|local| PathBuf::from(local).join("Programs").join("a").join("Git"))
        .into_iter()
        .collect()
}

#[cfg(not(any(target_os = "macos", windows)))]
fn installed() -> Vec<PathBuf> {
    Vec::new()
}

fn program() -> Option<PathBuf> {
    let file = format!("{PROGRAM}{}", std::env::consts::EXE_SUFFIX);
    let beside = std::env::current_exe()
        .ok()
        .and_then(|own| own.parent().map(Path::to_path_buf));
    installed()
        .into_iter()
        .chain(beside)
        .map(|folder| folder.join(&file))
        .find(|program| program.is_file())
}

impl GitApp {
    pub fn find(root: PathBuf, first_change: Option<String>) -> Option<Self> {
        Some(Self {
            program: program()?,
            root,
            first_change,
        })
    }

    pub fn show_changes(self) {
        let mut command = process::program(&self.program);
        command
            .current_dir(&self.root)
            .arg(&self.root)
            .args(["--mode", "changes"])
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(path) = self.first_change {
            command.arg("--select").arg(path);
        }
        let ended = command.spawn().and_then(|mut child| child.wait());
        if let Err(error) = ended {
            eprintln!("cannot run {}: {error}", self.program.display());
        }
    }
}
