use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use gpui::SharedString;

use crate::effects::{Boot, Effects};
use crate::elevation::Launch;
use crate::end_task::Outcome;
use crate::sample::cpu::{CpuInfo, CpuReading};
use crate::sample::memory::{MemoryInfo, MemoryReading};
use crate::sample::script::Script;
use crate::sample::{Identity, Machine, Process, Snapshot};
use crate::settings::Settings;

pub const VARIABLE: &str = "NOBS_FIXTURE";
pub const STATE_DIR: &str = "TASK_MANAGER_STATE_DIR";

const MB: u64 = 1024 * 1024;
const GB: u64 = 1024 * MB;
const CORES: usize = 4;
const SAMPLES: usize = 40;

pub fn requested() -> bool {
    std::env::var_os(VARIABLE).is_some_and(|v| v == "1")
}

pub fn boot() -> Boot {
    let dir = std::env::var_os(STATE_DIR).map(PathBuf::from);
    let (settings, notice) = Settings::load_in(dir.as_deref());
    let (sampler, results, script) = Script::start(true);
    for step in 0..SAMPLES {
        let wave = (step % 8) as f32 / 8.0;
        let mut processes = desktop();
        for p in &mut processes {
            p.cpu = p.cpu.map(|cpu| cpu * (0.5 + wave));
        }
        script.push(snapshot(processes));
    }
    Boot {
        elevated: false,
        settings,
        notice,
        sampler,
        results,
        effects: Arc::new(Recorder::default()),
        scripted_clock: true,
    }
}

#[derive(Default)]
pub struct Recorder {
    ended: Mutex<Vec<u32>>,
    restarts: Mutex<u32>,
}

#[cfg(test)]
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
