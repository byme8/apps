use std::collections::HashMap;
use std::time::Instant;

use gpui::SharedString;
use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation};
use windows::Win32::Foundation::STATUS_INFO_LENGTH_MISMATCH;
use windows::Win32::System::WindowsProgramming::SYSTEM_PROCESS_INFORMATION;

use super::gpu::{Gpu, GpuSample};
use super::win::{memory, read_details, system_times, unicode};
use super::{Identity, Process, SampleResult, Snapshot, net};

const BUFFER_SLACK: usize = 64 * 1024;
const QUERY_ATTEMPTS: usize = 8;
const SYSTEM_PID: u32 = 4;

const RESERVED1_WORKING_SET_PRIVATE: usize = 0;
const RESERVED1_CREATE_TIME: usize = 24;
const RESERVED1_USER_TIME: usize = 32;
const RESERVED1_KERNEL_TIME: usize = 40;
const RESERVED7_READ_TRANSFER: usize = 3;
const RESERVED7_WRITE_TRANSFER: usize = 4;

#[derive(Clone, Copy)]
struct Counters {
    cpu_time: u64,
    io_bytes: u64,
}

struct Raw {
    id: Identity,
    parent: u32,
    name: SharedString,
    private_working_set: u64,
    counters: Counters,
}

#[derive(Default)]
pub struct Reader {
    buffer: Vec<u64>,
    previous: HashMap<Identity, Counters>,
    details: HashMap<Identity, (SharedString, SharedString)>,
    system: Option<(u64, u64, Instant)>,
    gpu: Option<Option<Gpu>>,
}

impl Reader {
    pub fn open_gpu(&mut self) {
        if self.gpu.is_none() {
            self.gpu = Some(Gpu::open());
        }
    }

    pub fn sample(&mut self) -> SampleResult {
        let raw = self.query()?;
        let ids: Vec<Identity> = raw.iter().map(|r| r.id).collect();
        let mut gpu = match &mut self.gpu {
            Some(Some(source)) => Some(source.read(&ids)),
            Some(None) => None,
            None => Some(GpuSample {
                memory: Some(Vec::new()),
                ..GpuSample::default()
            }),
        };
        let gpu_memory = gpu.as_mut().and_then(|g| g.memory.take());
        let gpu_unreadable = gpu.as_ref().map_or(0, |g| g.memory_unreadable);
        let per_pid_memory = gpu_memory.as_ref().map(|list| {
            let mut sum: HashMap<u32, u64> = HashMap::new();
            for m in list {
                *sum.entry(m.pid).or_default() += m.dedicated;
            }
            sum
        });
        let network_state = net::state();
        let traffic = net::take();
        let network_on = network_state.measured();
        let (idle, total) = system_times()?;
        let at = Instant::now();
        let (cpu, elapsed_total, seconds) = match self.system {
            Some((last_idle, last_total, last_at)) => {
                let d_total = total.saturating_sub(last_total);
                let d_idle = idle.saturating_sub(last_idle);
                let busy = if d_total == 0 {
                    0.0
                } else {
                    1.0 - d_idle as f64 / d_total as f64
                };
                (
                    busy.clamp(0.0, 1.0) as f32,
                    d_total,
                    (at - last_at).as_secs_f64(),
                )
            }
            None => (0.0, 0, 0.0),
        };
        self.system = Some((idle, total, at));
        let mut processes = Vec::with_capacity(raw.len());
        let mut previous = HashMap::with_capacity(raw.len());
        let mut details = HashMap::with_capacity(raw.len());
        let mut disk_total = 0.0;
        let mut network_total = 0.0;
        for r in raw {
            let seen = self.previous.contains_key(&r.id);
            let (cpu_share, disk) = match self.previous.get(&r.id) {
                Some(last) if elapsed_total > 0 && seconds > 0.0 => {
                    let cpu = r.counters.cpu_time.saturating_sub(last.cpu_time) as f64
                        / elapsed_total as f64;
                    let io = r.counters.io_bytes.saturating_sub(last.io_bytes) as f64 / seconds;
                    (cpu.clamp(0.0, 1.0) as f32, io)
                }
                _ => (0.0, 0.0),
            };
            let network = match traffic.get(&r.id.pid) {
                Some(&bytes) if seen && seconds > 0.0 => bytes as f64 / seconds,
                _ => 0.0,
            };
            let gpu_share = gpu.as_ref().map(|g| match g.per_pid.get(&r.id.pid) {
                Some(&share) if seen => share,
                _ => 0.0,
            });
            disk_total += disk;
            network_total += network;
            previous.insert(r.id, r.counters);
            let (exe, command) = self
                .details
                .remove(&r.id)
                .unwrap_or_else(|| read_details(r.id.pid));
            details.insert(r.id, (exe.clone(), command.clone()));
            processes.push(Process {
                id: r.id,
                parent: (r.parent != 0).then_some(r.parent),
                name: r.name,
                cpu: Some(cpu_share),
                memory: Some(r.private_working_set),
                disk: Some(disk),
                gpu: gpu_share,
                gpu_memory: per_pid_memory
                    .as_ref()
                    .and_then(|m| m.get(&r.id.pid).copied()),
                network: network_on.then_some(network),
                exe,
                command,
            });
        }
        self.previous = previous;
        self.details = details;
        let (memory_used, memory_total) = memory()?;
        Ok(Snapshot {
            gpu_engines: gpu
                .as_mut()
                .map(|g| std::mem::take(&mut g.per_adapter))
                .unwrap_or_default(),
            gpu_memory,
            gpu_unreadable,
            machine: None,
            processes,
            cpu,
            memory_used,
            memory_total,
            disk: disk_total,
            gpu: gpu.map(|g| g.busiest),
            network: network_on.then_some(network_total),
            network_state,
            fixed_only: false,
        })
    }

    fn query(&mut self) -> Result<Vec<Raw>, String> {
        if self.buffer.is_empty() {
            self.buffer.resize(BUFFER_SLACK * 4 / 8, 0);
        }
        let mut filled = None;
        for _ in 0..QUERY_ATTEMPTS {
            let bytes = self.buffer.len() * 8;
            let mut needed = 0u32;
            // SAFETY: the buffer is writable for `bytes` bytes and outlives the call.
            let status = unsafe {
                NtQuerySystemInformation(
                    SystemProcessInformation,
                    self.buffer.as_mut_ptr().cast(),
                    bytes as u32,
                    &mut needed,
                )
            };
            if status == STATUS_INFO_LENGTH_MISMATCH {
                let grown = (needed as usize + BUFFER_SLACK).max(bytes * 2);
                self.buffer.resize(grown.div_ceil(8), 0);
                continue;
            }
            if status.is_err() {
                return Err(format!(
                    "the process list could not be read (NTSTATUS {:#010X})",
                    status.0
                ));
            }
            filled = Some((needed as usize).min(bytes));
            break;
        }
        let Some(filled) = filled else {
            return Err(format!(
                "the process list could not be read: it outgrew the buffer {QUERY_ATTEMPTS} times"
            ));
        };
        let base = self.buffer.as_ptr().cast::<u8>();
        let mut out = Vec::with_capacity(512);
        let mut offset = 0usize;
        loop {
            if offset + size_of::<SYSTEM_PROCESS_INFORMATION>() > filled {
                break;
            }
            // SAFETY: the entry's fixed part lies inside the bytes the kernel filled (checked above), and
            // entries are 8-byte aligned like the u64 buffer.
            let info = unsafe { &*base.add(offset).cast::<SYSTEM_PROCESS_INFORMATION>() };
            if let Some(raw) = parse(info) {
                out.push(raw);
            }
            if info.NextEntryOffset == 0 {
                break;
            }
            offset += info.NextEntryOffset as usize;
        }
        Ok(out)
    }
}

fn le(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap_or_default())
}

fn parse(info: &SYSTEM_PROCESS_INFORMATION) -> Option<Raw> {
    let pid = info.UniqueProcessId.0 as usize as u32;
    if pid == 0 {
        return None;
    }
    let r1 = &info.Reserved1;
    let name = match unicode(&info.ImageName) {
        n if !n.is_empty() => n,
        _ if pid == SYSTEM_PID => "System".to_owned(),
        _ => pid.to_string(),
    };
    let transfer =
        info.Reserved7[RESERVED7_READ_TRANSFER] + info.Reserved7[RESERVED7_WRITE_TRANSFER];
    Some(Raw {
        id: Identity {
            pid,
            start: le(r1, RESERVED1_CREATE_TIME),
        },
        parent: info.Reserved2 as usize as u32,
        name: name.into(),
        private_working_set: le(r1, RESERVED1_WORKING_SET_PRIVATE),
        counters: Counters {
            cpu_time: le(r1, RESERVED1_USER_TIME) + le(r1, RESERVED1_KERNEL_TIME),
            io_bytes: transfer.max(0) as u64,
        },
    })
}
