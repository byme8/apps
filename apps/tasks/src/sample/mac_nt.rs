use std::collections::HashMap;
use std::time::Instant;

use gpui::SharedString;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use super::{Identity, Process, SampleResult, Snapshot, net};

#[derive(Default)]
pub struct Reader {
    sys: System,
    last: Option<Instant>,
    details: HashMap<Identity, (SharedString, SharedString)>,
}

impl Reader {
    pub fn open_gpu(&mut self) {}

    pub fn sample(&mut self) -> SampleResult {
        let now = Instant::now();
        let seconds = self.last.map(|t| (now - t).as_secs_f64()).unwrap_or(0.0);
        self.last = Some(now);

        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        let refresh = ProcessRefreshKind::nothing()
            .with_cpu()
            .with_memory()
            .with_disk_usage()
            .with_exe(UpdateKind::OnlyIfNotSet)
            .with_cmd(UpdateKind::OnlyIfNotSet);
        self.sys
            .refresh_processes_specifics(ProcessesToUpdate::All, true, refresh);

        let logical = self.sys.cpus().len().max(1) as f32;
        let cpu_total = (self.sys.global_cpu_usage() / 100.0).clamp(0.0, 1.0);
        let memory_total = self.sys.total_memory();
        let memory_used = memory_total.saturating_sub(self.sys.available_memory());

        let mut processes = Vec::with_capacity(self.sys.processes().len());
        let mut details = HashMap::with_capacity(self.sys.processes().len());
        let mut disk_total = 0.0;

        for (&pid, proc) in self.sys.processes() {
            let pid_u32 = pid.as_u32();
            if pid_u32 == 0 {
                continue;
            }
            let id = Identity {
                pid: pid_u32,
                start: proc.start_time(),
            };
            let cpu = (proc.cpu_usage() / (100.0 * logical)).clamp(0.0, 1.0);
            let io = proc.disk_usage();
            let disk = if seconds > 0.0 {
                (io.read_bytes + io.written_bytes) as f64 / seconds
            } else {
                0.0
            };
            disk_total += disk;
            let (exe, command) = self.details.remove(&id).unwrap_or_else(|| {
                let exe: SharedString = proc
                    .exe()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default()
                    .into();
                let cmd: SharedString = proc
                    .cmd()
                    .iter()
                    .map(|s| s.to_string_lossy())
                    .collect::<Vec<_>>()
                    .join(" ")
                    .into();
                (exe, cmd)
            });
            details.insert(id, (exe.clone(), command.clone()));
            processes.push(Process {
                id,
                parent: proc.parent().map(|p| p.as_u32()).filter(|&p| p != 0),
                name: proc.name().to_string_lossy().into_owned().into(),
                cpu: Some(cpu),
                memory: Some(proc.memory()),
                disk: Some(disk),
                gpu: None,
                gpu_memory: None,
                network: None,
                exe,
                command,
            });
        }
        self.details = details;

        Ok(Snapshot {
            gpu_engines: HashMap::new(),
            gpu_memory: None,
            gpu_unreadable: 0,
            machine: None,
            processes,
            cpu: cpu_total,
            memory_used,
            memory_total,
            disk: disk_total,
            gpu: None,
            network: None,
            network_state: net::state(),
            fixed_only: false,
        })
    }
}
