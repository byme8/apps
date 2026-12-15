use std::collections::HashMap;
use std::sync::Arc;

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Ioctl::{
    DISK_GEOMETRY_EX, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, IOCTL_STORAGE_QUERY_PROPERTY,
    PropertyStandardQuery, STORAGE_DEVICE_DESCRIPTOR, STORAGE_PROPERTY_QUERY,
    StorageDeviceProperty,
};
use windows::core::{HSTRING, w};

use super::machine::{DiskInfo, DiskReading};
use super::pdh::Query;

const IDLE: usize = 0;
const READ: usize = 1;
const WRITE: usize = 2;
const FULL: f64 = 100.0;
const DESCRIPTOR_BYTES: usize = 1024;

pub struct Disks {
    query: Option<Query>,
    info: HashMap<u32, Arc<DiskInfo>>,
}

fn instance(name: &str) -> Option<(u32, String)> {
    let (number, volumes) = name.split_once(' ').unwrap_or((name, ""));
    Some((number.parse().ok()?, volumes.trim().to_owned()))
}

impl Disks {
    pub fn open() -> Disks {
        Disks {
            query: Query::open(&[
                w!(r"\PhysicalDisk(*)\% Idle Time"),
                w!(r"\PhysicalDisk(*)\Disk Read Bytes/sec"),
                w!(r"\PhysicalDisk(*)\Disk Write Bytes/sec"),
            ]),
            info: HashMap::new(),
        }
    }

    pub fn read(&mut self) -> Vec<DiskReading> {
        let Some(query) = &mut self.query else {
            return Vec::new();
        };
        if !query.collect() {
            return Vec::new();
        }
        let reads: HashMap<String, f64> = query.array(READ).into_iter().collect();
        let writes: HashMap<String, f64> = query.array(WRITE).into_iter().collect();
        let mut out: Vec<DiskReading> = query
            .array(IDLE)
            .into_iter()
            .filter_map(|(name, idle)| {
                let (number, volumes) = instance(&name)?;
                let info = self
                    .info
                    .entry(number)
                    .or_insert_with(|| Arc::new(disk_info(number)))
                    .clone();
                Some(DiskReading {
                    number,
                    volumes,
                    active: ((FULL - idle).clamp(0.0, FULL) / FULL) as f32,
                    read: reads.get(&name).copied().unwrap_or(0.0).max(0.0),
                    write: writes.get(&name).copied().unwrap_or(0.0).max(0.0),
                    info,
                })
            })
            .collect();
        out.sort_by_key(|d| d.number);
        self.info.retain(|n, _| out.iter().any(|d| d.number == *n));
        out
    }
}

fn disk_info(number: u32) -> DiskInfo {
    let path = HSTRING::from(format!(r"\\.\PhysicalDrive{number}"));
    // SAFETY: the path is a NUL-terminated string; access 0 opens the device for queries only.
    let handle = unsafe {
        CreateFileW(
            &path,
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
    };
    let Ok(handle) = handle else {
        return DiskInfo {
            model: None,
            capacity: None,
        };
    };
    let info = DiskInfo {
        model: model(handle),
        capacity: capacity(handle),
    };
    // SAFETY: `handle` came from CreateFileW and is closed once.
    let _ = unsafe { CloseHandle(handle) };
    info
}

fn capacity(handle: HANDLE) -> Option<u64> {
    let mut geometry = DISK_GEOMETRY_EX::default();
    let mut returned = 0u32;
    // SAFETY: `geometry` is writable for its size and outlives the call.
    unsafe {
        DeviceIoControl(
            handle,
            IOCTL_DISK_GET_DRIVE_GEOMETRY_EX,
            None,
            0,
            Some((&raw mut geometry).cast()),
            size_of::<DISK_GEOMETRY_EX>() as u32,
            Some(&mut returned),
            None,
        )
    }
    .ok()?;
    u64::try_from(geometry.DiskSize).ok().filter(|&n| n > 0)
}

fn model(handle: HANDLE) -> Option<String> {
    let query = STORAGE_PROPERTY_QUERY {
        PropertyId: StorageDeviceProperty,
        QueryType: PropertyStandardQuery,
        ..Default::default()
    };
    let mut buffer = vec![0u64; DESCRIPTOR_BYTES / 8];
    let mut returned = 0u32;
    // SAFETY: the query is readable and the buffer writable for the sizes passed.
    unsafe {
        DeviceIoControl(
            handle,
            IOCTL_STORAGE_QUERY_PROPERTY,
            Some((&raw const query).cast()),
            size_of::<STORAGE_PROPERTY_QUERY>() as u32,
            Some(buffer.as_mut_ptr().cast()),
            DESCRIPTOR_BYTES as u32,
            Some(&mut returned),
            None,
        )
    }
    .ok()?;
    let bytes = buffer.as_ptr().cast::<u8>();
    let filled = (returned as usize).min(DESCRIPTOR_BYTES);
    // SAFETY: the buffer is 8-byte aligned and starts with the descriptor on success.
    let descriptor = unsafe { &*bytes.cast::<STORAGE_DEVICE_DESCRIPTOR>() };
    let offset = descriptor.ProductIdOffset as usize;
    if offset == 0 || offset >= filled {
        return None;
    }
    // SAFETY: `offset..filled` lies inside the bytes the driver wrote.
    let tail = unsafe { std::slice::from_raw_parts(bytes.add(offset), filled - offset) };
    let end = tail.iter().position(|&b| b == 0).unwrap_or(tail.len());
    let text = String::from_utf8_lossy(&tail[..end]).trim().to_owned();
    (!text.is_empty()).then_some(text)
}
