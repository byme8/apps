use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::pid::is_running;
use crate::sample::Process;

pub use crate::fixture::{Recorder, desktop, process, snapshot};

fn root() -> PathBuf {
    std::env::temp_dir().join("task-manager-e2e")
}

pub fn remove_abandoned() {
    let real_folder = std::fs::symlink_metadata(root()).is_ok_and(|m| m.is_dir());
    if !real_folder {
        return;
    }
    let Ok(entries) = std::fs::read_dir(root()) else {
        return;
    };
    for entry in entries.flatten() {
        let owner = entry.file_name().to_str().and_then(|name| {
            let pid = name.split('-').next()?;
            pid.bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| pid.parse::<u32>().ok())?
        });
        let is_folder = entry.file_type().is_ok_and(|t| t.is_dir());
        if is_folder && owner.is_some_and(|pid| !is_running(pid)) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

pub struct Folder(PathBuf);

impl Folder {
    pub fn new(test: &str) -> Folder {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let name = format!("{}-{test}-{nanos}", std::process::id());
        let path = root().join(name);
        std::fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    pub fn with_groups(test: &str, groups: &[(&str, &str)]) -> Folder {
        let folder = Folder::new(test);
        let list: Vec<serde_json::Value> = groups
            .iter()
            .map(|(name, pattern)| serde_json::json!({ "name": name, "pattern": pattern }))
            .collect();
        let text = serde_json::json!({ "groups": list }).to_string();
        std::fs::write(folder.path().join("settings.json"), text).unwrap();
        folder
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn build() -> Vec<Process> {
    let mut all = desktop();
    all.extend([
        process(450, Some(100), "WindowsTerminal.exe"),
        process(500, Some(450), "cargo.exe"),
        process(510, Some(500), "build-script-build.exe"),
        process(520, Some(510), "rustc.exe"),
        process(530, Some(500), "rustc.exe"),
        process(540, Some(530), "link.exe"),
    ]);
    all
}

pub fn set_cpu(processes: &mut [Process], pid: u32, cpu: f32) {
    let p = processes.iter_mut().find(|p| p.id.pid == pid).unwrap();
    p.cpu = Some(cpu);
}
