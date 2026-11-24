use sysinfo::{CpuRefreshKind, ProcessesToUpdate, RefreshKind, System};

#[derive(Default)]
pub struct CpuReading {
    pub total: Option<f32>,
    pub cores: Vec<f32>,
    pub speed_mhz: Option<f64>,
    pub processes: Option<u32>,
    pub threads: Option<u32>,
    pub handles: Option<u32>,
    pub uptime_seconds: u64,
}

pub struct CpuInfo {
    pub model: Option<String>,
    pub base_mhz: Option<u32>,
    pub sockets: Option<usize>,
    pub cores: Option<usize>,
    pub logical: usize,
}

pub struct Cpu {
    sys: System,
}

impl Cpu {
    pub fn open() -> Cpu {
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
        );
        sys.refresh_cpu_all();
        Cpu { sys }
    }

    pub fn read(&mut self) -> CpuReading {
        self.sys.refresh_cpu_all();
        self.sys.refresh_processes(ProcessesToUpdate::All, true);
        let cores: Vec<f32> = self
            .sys
            .cpus()
            .iter()
            .map(|c| (c.cpu_usage() / 100.0).clamp(0.0, 1.0))
            .collect();
        let total = Some((self.sys.global_cpu_usage() / 100.0).clamp(0.0, 1.0));
        let freq = self
            .sys
            .cpus()
            .first()
            .map(|c| c.frequency())
            .filter(|&f| f > 0)
            .map(|f| f as f64);
        CpuReading {
            total,
            cores,
            speed_mhz: freq,
            processes: Some(self.sys.processes().len() as u32),
            threads: None,
            handles: None,
            uptime_seconds: System::uptime(),
        }
    }
}

impl CpuInfo {
    pub fn read() -> CpuInfo {
        let sys = System::new_with_specifics(
            RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
        );
        let first = sys.cpus().first();
        let model = first
            .map(|c| c.brand().trim().to_owned())
            .filter(|s| !s.is_empty());
        let base_mhz = first.map(|c| c.frequency() as u32).filter(|&f| f > 0);
        CpuInfo {
            model,
            base_mhz,
            sockets: Some(1),
            cores: System::physical_core_count(),
            logical: sys.cpus().len().max(1),
        }
    }
}
