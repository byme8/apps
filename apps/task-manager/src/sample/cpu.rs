use windows::Win32::System::ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION};
use windows::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW,
};
use windows::Win32::System::SystemInformation::{
    GetLogicalProcessorInformationEx, GetTickCount64, RelationAll, RelationProcessorCore,
    RelationProcessorPackage, SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
};
use windows::Win32::System::Threading::{ALL_PROCESSOR_GROUPS, GetActiveProcessorCount};
use windows::core::w;

use super::pdh::Query;

const UTILITY: usize = 0;
const PERFORMANCE: usize = 1;
const FREQUENCY: usize = 2;
const TOTAL: &str = "_Total";
const FULL: f64 = 100.0;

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
    query: Option<Query>,
}

pub fn performance_info() -> Option<PERFORMANCE_INFORMATION> {
    let mut info = PERFORMANCE_INFORMATION {
        cb: size_of::<PERFORMANCE_INFORMATION>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a valid PERFORMANCE_INFORMATION and `cb` is its size.
    unsafe { GetPerformanceInfo(&mut info, info.cb) }.ok()?;
    Some(info)
}

fn share(value: f64) -> f32 {
    (value.clamp(0.0, FULL) / FULL) as f32
}

fn core_order(name: &str) -> Option<(u32, u32)> {
    let (group, number) = name.split_once(',')?;
    Some((group.parse().ok()?, number.parse().ok()?))
}

impl Cpu {
    pub fn open() -> Cpu {
        Cpu {
            query: Query::open(&[
                w!(r"\Processor Information(*)\% Processor Utility"),
                w!(r"\Processor Information(_Total)\% Processor Performance"),
                w!(r"\Processor Information(_Total)\Processor Frequency"),
            ]),
        }
    }

    pub fn read(&mut self) -> CpuReading {
        let info = performance_info();
        // SAFETY: GetTickCount64 has no preconditions.
        let uptime_seconds = unsafe { GetTickCount64() } / 1000;
        let mut out = CpuReading {
            processes: info.map(|i| i.ProcessCount),
            threads: info.map(|i| i.ThreadCount),
            handles: info.map(|i| i.HandleCount),
            uptime_seconds,
            ..Default::default()
        };
        let Some(query) = &mut self.query else {
            return out;
        };
        if !query.collect() {
            return out;
        }
        let mut cores = Vec::new();
        for (name, value) in query.array(UTILITY) {
            if name == TOTAL {
                out.total = Some(share(value));
            } else if let Some(order) = core_order(&name) {
                cores.push((order, share(value)));
            }
        }
        cores.sort_by_key(|(order, _)| *order);
        out.cores = cores.into_iter().map(|(_, v)| v).collect();
        out.speed_mhz = match (query.value(PERFORMANCE), query.value(FREQUENCY)) {
            (Some(p), Some(f)) if f > 0.0 => Some(p / FULL * f),
            _ => None,
        };
        out
    }
}

fn registry_text(value: windows::core::PCWSTR) -> Option<String> {
    let mut buf = [0u16; 256];
    let mut bytes = (buf.len() * 2) as u32;
    // SAFETY: `buf` is writable for `bytes` bytes and the strings are NUL-terminated literals.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0"),
            value,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    if status.is_err() {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]).trim().to_owned()).filter(|s| !s.is_empty())
}

fn registry_number(value: windows::core::PCWSTR) -> Option<u32> {
    let mut number = 0u32;
    let mut bytes = 4u32;
    // SAFETY: `number` is writable for 4 bytes, the size of a REG_DWORD.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0"),
            value,
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut number).cast()),
            Some(&mut bytes),
        )
    };
    status.is_ok().then_some(number)
}

fn topology() -> Option<(usize, usize)> {
    let mut bytes = 0u32;
    // SAFETY: with no buffer the call only reports the size needed.
    let _ = unsafe { GetLogicalProcessorInformationEx(RelationAll, None, &mut bytes) };
    let mut buffer = vec![0u64; (bytes as usize).div_ceil(8)];
    // SAFETY: `buffer` is writable for at least `bytes` bytes and 8-byte aligned.
    unsafe {
        GetLogicalProcessorInformationEx(RelationAll, Some(buffer.as_mut_ptr().cast()), &mut bytes)
    }
    .ok()?;
    let base = buffer.as_ptr().cast::<u8>();
    let (mut sockets, mut cores, mut offset) = (0, 0, 0usize);
    while offset + size_of::<u32>() * 2 <= bytes as usize {
        // SAFETY: each record starts inside the filled bytes, with its relationship and size first.
        let entry = unsafe {
            &*base
                .add(offset)
                .cast::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX>()
        };
        if entry.Relationship == RelationProcessorPackage {
            sockets += 1;
        } else if entry.Relationship == RelationProcessorCore {
            cores += 1;
        }
        if entry.Size == 0 {
            break;
        }
        offset += entry.Size as usize;
    }
    Some((sockets, cores))
}

impl CpuInfo {
    pub fn read() -> CpuInfo {
        let topology = topology();
        CpuInfo {
            model: registry_text(w!("ProcessorNameString")),
            base_mhz: registry_number(w!("~MHz")),
            sockets: topology.map(|t| t.0).filter(|&n| n > 0),
            cores: topology.map(|t| t.1).filter(|&n| n > 0),
            // SAFETY: GetActiveProcessorCount has no preconditions.
            logical: unsafe { GetActiveProcessorCount(ALL_PROCESSOR_GROUPS) } as usize,
        }
    }
}
