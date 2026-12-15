use windows::Win32::System::SystemInformation::{
    GetPhysicallyInstalledSystemMemory, GetSystemFirmwareTable, GlobalMemoryStatusEx,
    MEMORYSTATUSEX, RSMB,
};
use windows::core::w;

use super::cpu::performance_info;
use super::pdh::Query;

const KB: u64 = 1024;
const RAW_HEADER: usize = 8;
const MEMORY_DEVICE: u8 = 17;
const END_OF_TABLE: u8 = 127;
const SIZE_AT: usize = 0x0C;
const SPEED_AT: usize = 0x15;
const CONFIGURED_SPEED_AT: usize = 0x20;
const UNKNOWN_SPEED: u16 = 0xFFFF;

pub struct MemoryReading {
    pub total: u64,
    pub available: u64,
    pub committed: Option<u64>,
    pub commit_limit: Option<u64>,
    pub cached: Option<u64>,
    pub paged: Option<u64>,
    pub nonpaged: Option<u64>,
}

pub struct MemoryInfo {
    pub installed: Option<u64>,
    pub speed: Option<u32>,
    pub slots: Option<(u32, u32)>,
}

pub struct Memory {
    query: Option<Query>,
}

impl Memory {
    pub fn open() -> Memory {
        Memory {
            query: Query::open(&[
                w!(r"\Memory\Standby Cache Reserve Bytes"),
                w!(r"\Memory\Standby Cache Normal Priority Bytes"),
                w!(r"\Memory\Standby Cache Core Bytes"),
                w!(r"\Memory\Modified Page List Bytes"),
            ]),
        }
    }

    pub fn read(&mut self) -> Option<MemoryReading> {
        let mut status = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        // SAFETY: `status` is a valid MEMORYSTATUSEX with dwLength set, as the API requires.
        unsafe { GlobalMemoryStatusEx(&mut status) }.ok()?;
        let info = performance_info();
        let pages = |n: usize| info.map(|i| n as u64 * i.PageSize as u64);
        let cached = self.query.as_mut().and_then(|q| {
            if !q.collect() {
                return None;
            }
            (0..4)
                .map(|i| q.value(i))
                .sum::<Option<f64>>()
                .map(|b| b as u64)
        });
        Some(MemoryReading {
            total: status.ullTotalPhys,
            available: status.ullAvailPhys,
            committed: info.and_then(|i| pages(i.CommitTotal)),
            commit_limit: info.and_then(|i| pages(i.CommitLimit)),
            cached,
            paged: info.and_then(|i| pages(i.KernelPaged)),
            nonpaged: info.and_then(|i| pages(i.KernelNonpaged)),
        })
    }
}

fn word(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn smbios() -> Option<Vec<u8>> {
    // SAFETY: with no buffer the call only reports the size needed.
    let size = unsafe { GetSystemFirmwareTable(RSMB, 0, None) };
    if size == 0 {
        return None;
    }
    let mut buffer = vec![0u8; size as usize];
    // SAFETY: `buffer` is writable for its whole length.
    let written = unsafe { GetSystemFirmwareTable(RSMB, 0, Some(&mut buffer)) };
    (written as usize == buffer.len()).then_some(buffer)
}

fn memory_devices() -> Option<(Option<u32>, (u32, u32))> {
    let raw = smbios()?;
    let table = raw.get(RAW_HEADER..)?;
    let (mut speed, mut used, mut slots, mut at) = (None::<u32>, 0, 0, 0usize);
    while at + 4 <= table.len() {
        let kind = table[at];
        let length = table[at + 1] as usize;
        if kind == END_OF_TABLE || length < 4 {
            break;
        }
        let formatted = table.get(at..at + length)?;
        if kind == MEMORY_DEVICE {
            slots += 1;
            let size = word(formatted, SIZE_AT).unwrap_or(0);
            if size != 0 && size != 0xFFFF {
                used += 1;
                let configured =
                    word(formatted, CONFIGURED_SPEED_AT).filter(|&s| s != 0 && s != UNKNOWN_SPEED);
                let rated = word(formatted, SPEED_AT).filter(|&s| s != 0 && s != UNKNOWN_SPEED);
                if let Some(s) = configured.or(rated) {
                    speed = Some(speed.map_or(s as u32, |v| v.max(s as u32)));
                }
            }
        }
        let mut end = at + length;
        while end + 1 < table.len() && !(table[end] == 0 && table[end + 1] == 0) {
            end += 1;
        }
        at = end + 2;
    }
    (slots > 0).then_some((speed, (used, slots)))
}

impl MemoryInfo {
    pub fn read() -> MemoryInfo {
        let mut kilobytes = 0u64;
        // SAFETY: `kilobytes` is a valid out-pointer.
        let installed = unsafe { GetPhysicallyInstalledSystemMemory(&mut kilobytes) }
            .ok()
            .map(|()| kilobytes * KB);
        let devices = memory_devices();
        MemoryInfo {
            installed,
            speed: devices.and_then(|d| d.0),
            slots: devices.map(|d| d.1),
        }
    }
}
