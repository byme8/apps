#[cfg(target_os = "windows")]
mod adapters;
#[cfg(not(target_os = "windows"))]
#[path = "mac_adapters.rs"]
mod adapters;
#[cfg(target_os = "windows")]
pub mod cpu;
#[cfg(not(target_os = "windows"))]
#[path = "mac_cpu.rs"]
pub mod cpu;
#[cfg(target_os = "windows")]
mod disks;
#[cfg(not(target_os = "windows"))]
#[path = "mac_disks.rs"]
mod disks;
#[cfg(target_os = "windows")]
pub mod gpu;
#[cfg(not(target_os = "windows"))]
#[path = "mac_gpu.rs"]
pub mod gpu;
#[cfg(target_os = "windows")]
mod gpu_memory;
#[cfg(target_os = "windows")]
mod gpus;
#[cfg(not(target_os = "windows"))]
#[path = "mac_gpus.rs"]
mod gpus;
pub mod machine;
#[cfg(target_os = "windows")]
pub mod memory;
#[cfg(not(target_os = "windows"))]
#[path = "mac_memory.rs"]
pub mod memory;
#[cfg(target_os = "windows")]
pub mod net;
#[cfg(not(target_os = "windows"))]
#[path = "mac_net.rs"]
pub mod net;
#[cfg(target_os = "windows")]
mod nt;
#[cfg(not(target_os = "windows"))]
#[path = "mac_nt.rs"]
mod nt;
#[cfg(target_os = "windows")]
mod pdh;
#[cfg(test)]
pub mod script;
#[cfg(target_os = "windows")]
mod win;

use std::collections::HashMap;
use std::time::{Duration, Instant};

pub use gpu::GpuProcessMemory;
pub use machine::{Machine, MachineReader};

use flume::{Receiver, RecvTimeoutError, Sender};
use gpui::SharedString;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Identity {
    pub pid: u32,
    pub start: u64,
}

#[derive(Clone)]
pub struct Process {
    pub id: Identity,
    pub parent: Option<u32>,
    pub name: SharedString,
    pub cpu: Option<f32>,
    pub memory: Option<u64>,
    pub disk: Option<f64>,
    pub gpu: Option<f32>,
    pub gpu_memory: Option<u64>,
    pub network: Option<f64>,
    pub exe: SharedString,
    pub command: SharedString,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
#[allow(dead_code)]
pub enum Network {
    #[default]
    NotElevated,
    Starting,
    Running,
    Failed(String),
    Stopped(String),
}

impl Network {
    #[allow(dead_code)]
    pub fn measured(&self) -> bool {
        matches!(self, Network::Starting | Network::Running)
    }
}

#[derive(Default)]
pub struct Snapshot {
    pub machine: Option<Machine>,
    pub gpu_engines: HashMap<String, f32>,
    pub gpu_memory: Option<Vec<GpuProcessMemory>>,
    pub gpu_unreadable: usize,
    pub processes: Vec<Process>,
    pub cpu: f32,
    pub memory_used: u64,
    pub memory_total: u64,
    pub disk: f64,
    pub gpu: Option<f32>,
    pub network: Option<f64>,
    pub network_state: Network,
    pub fixed_only: bool,
}

const NEVER: Duration = Duration::from_secs(60 * 60 * 24 * 365);

pub type SampleResult = Result<Snapshot, String>;

pub enum Command {
    Interval(Option<Duration>),
    Now,
    OpenMachine,
}

#[derive(Clone)]
pub enum Sampler {
    Thread(Sender<Command>),
    #[cfg(test)]
    Script(script::Script),
}

impl Sampler {
    pub fn start(interval: Option<Duration>) -> (Self, Receiver<SampleResult>) {
        let (commands, inbox) = flume::unbounded();
        let (results, outbox) = flume::bounded(1);
        std::thread::Builder::new()
            .name("sampler".into())
            .spawn(move || run(inbox, results, interval))
            .expect("the sampler thread could not be started");
        (Self::Thread(commands), outbox)
    }

    fn send(&self, command: Command) {
        match self {
            Sampler::Thread(commands) => {
                let _ = commands.send(command);
            }
            #[cfg(test)]
            Sampler::Script(script) => script.command(command),
        }
    }

    pub fn set_interval(&self, interval: Option<Duration>) {
        self.send(Command::Interval(interval));
    }

    pub fn sample_now(&self) {
        self.send(Command::Now);
    }

    pub fn open_machine(&self) {
        self.send(Command::OpenMachine);
    }
}

fn run(inbox: Receiver<Command>, results: Sender<SampleResult>, mut interval: Option<Duration>) {
    let mut reader = nt::Reader::default();
    let mut machine: Option<MachineReader> = None;
    let mut next = Instant::now();
    loop {
        let now = Instant::now();
        if now >= next {
            let mut result = reader.sample();
            if let (Ok(snapshot), Some(m)) = (&mut result, &mut machine) {
                snapshot.machine = Some(m.read(&snapshot.gpu_engines));
            }
            if results.send(result).is_err() {
                return;
            }
            reader.open_gpu();
            let period = interval.unwrap_or(Duration::ZERO);
            next = (next + period).max(Instant::now());
        }
        let command = match interval {
            Some(_) => inbox.recv_deadline(next),
            None => inbox.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match command {
            Ok(Command::Interval(changed)) => {
                interval = changed;
                next = Instant::now() + changed.unwrap_or(NEVER);
            }
            Ok(Command::Now) => next = Instant::now(),
            Ok(Command::OpenMachine) => {
                if machine.is_some() {
                    continue;
                }
                let m = machine.insert(MachineReader::open());
                if interval.is_some() {
                    next = Instant::now();
                } else {
                    let fixed = Snapshot {
                        machine: Some(m.read(&HashMap::new())),
                        fixed_only: true,
                        ..Snapshot::default()
                    };
                    if results.send(Ok(fixed)).is_err() {
                        return;
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}
