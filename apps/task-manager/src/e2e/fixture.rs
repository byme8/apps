use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::SharedString;
use windows::Win32::Foundation::{CloseHandle, ERROR_INVALID_PARAMETER};
use windows::Win32::System::Threading::{
    GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

use crate::effects::Effects;
use crate::elevation::Launch;
use crate::end_task::Outcome;
use crate::sample::cpu::{CpuInfo, CpuReading};
use crate::sample::memory::{MemoryInfo, MemoryReading};
use crate::sample::{Identity, Machine, Process, Snapshot};

const MB: u64 = 1024 * 1024;
const GB: u64 = 1024 * MB;
const CORES: usize = 4;

const STILL_ACTIVE: u32 = 259;

fn root() -> PathBuf {
    std::env::temp_dir().join("task-manager-e2e")
}

fn is_running(pid: u32) -> bool {
    // SAFETY: the handle is opened for query only, used for one call and closed once.
    unsafe {
        match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            Ok(handle) => {
                let mut code = 0u32;
                let live = GetExitCodeProcess(handle, &mut code).is_err() || code == STILL_ACTIVE;
                let _ = CloseHandle(handle);
                live
            }
            Err(e) => e.code() != ERROR_INVALID_PARAMETER.to_hresult(),
        }
    }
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

#[derive(Default)]
pub struct Recorder {
    ended: Mutex<Vec<u32>>,
    restarts: Mutex<u32>,
}

impl Recorder {
    #[expect(dead_code, reason = "read by the tests that click the restart button")]
    pub fn restarts(&self) -> u32 {
        *self.restarts.lock().unwrap()
    }

    pub fn ended(&self) -> Vec<u32> {
        self.ended.lock().unwrap().clone()
    }
}

impl Effects for Recorder {
    fn end_all(&self, targets: Vec<(Identity, SharedString)>) -> Vec<(SharedString, Outcome)> {
        let mut ended = self.ended.lock().unwrap();
        ended.extend(targets.iter().map(|(id, _)| id.pid));
        targets
            .into_iter()
            .map(|(_, name)| (name, Outcome::Ended))
            .collect()
    }

    fn open_location(&self, _: &str) -> Result<(), String> {
        Err("Explorer is not opened under test".into())
    }

    fn restart_elevated(&self, _: isize) -> Result<Launch, String> {
        *self.restarts.lock().unwrap() += 1;
        Ok(Launch::Declined)
    }
}

pub fn process(pid: u32, parent: Option<u32>, name: &str) -> Process {
    let exe = format!(r"C:\Program Files\Fixture\{name}");
    Process {
        id: Identity {
            pid,
            start: u64::from(pid),
        },
        parent,
        name: name.to_owned().into(),
        cpu: Some(0.0),
        memory: Some(64 * MB),
        disk: Some(0.0),
        gpu: None,
        gpu_memory: None,
        network: None,
        command: format!("\"{exe}\"").into(),
        exe: exe.into(),
    }
}

fn busy(mut p: Process, cpu: f32) -> Process {
    p.cpu = Some(cpu);
    p
}

fn running(mut p: Process, command: &str) -> Process {
    p.command = command.to_owned().into();
    p
}

pub fn desktop() -> Vec<Process> {
    vec![
        process(4, None, "System"),
        busy(process(100, None, "explorer.exe"), 0.01),
        busy(process(150, None, "MsMpEng.exe"), 0.30),
        process(200, Some(100), "code.exe"),
        process(210, Some(200), "code.exe"),
        running(
            process(300, Some(200), "node.exe"),
            r"node.exe C:\work\site\node_modules\vite\bin\vite.js --port 5173",
        ),
        running(
            process(310, Some(200), "node.exe"),
            r"node.exe C:\work\api\server.js",
        ),
        busy(process(400, Some(100), "chrome.exe"), 0.05),
    ]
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

fn machine(cpu: f32) -> Machine {
    Machine {
        cpu: CpuReading {
            total: Some(cpu),
            cores: vec![cpu; CORES],
            speed_mhz: Some(3000.0),
            processes: Some(10),
            threads: Some(100),
            handles: Some(1000),
            uptime_seconds: 3600,
        },
        cpu_info: Arc::new(CpuInfo {
            model: Some("Fixture CPU".into()),
            base_mhz: Some(3000),
            sockets: Some(1),
            cores: Some(CORES),
            logical: CORES,
        }),
        memory: Some(MemoryReading {
            total: 16 * GB,
            available: 6 * GB,
            committed: None,
            commit_limit: None,
            cached: None,
            paged: None,
            nonpaged: None,
        }),
        memory_info: Arc::new(MemoryInfo {
            installed: Some(16 * GB),
            speed: None,
            slots: None,
        }),
        disks: Vec::new(),
        adapters: Vec::new(),
        gpus: Vec::new(),
    }
}

pub fn snapshot(processes: Vec<Process>) -> Snapshot {
    let cpu: f32 = processes.iter().filter_map(|p| p.cpu).sum();
    Snapshot {
        machine: Some(machine(cpu)),
        processes,
        cpu,
        memory_used: 10 * GB,
        memory_total: 16 * GB,
        ..Snapshot::default()
    }
}
