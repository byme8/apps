use std::collections::HashMap;
use std::sync::Arc;

use super::adapters::Adapters;
use super::cpu::{Cpu, CpuInfo, CpuReading};
use super::disks::Disks;
use super::gpus::Gpus;
use super::memory::{Memory, MemoryInfo, MemoryReading};

pub struct DiskInfo {
    pub model: Option<String>,
    pub capacity: Option<u64>,
}

pub struct DiskReading {
    pub number: u32,
    pub volumes: String,
    pub active: f32,
    pub read: f64,
    pub write: f64,
    pub info: Arc<DiskInfo>,
}

pub struct AdapterInfo {
    pub description: String,
    pub connection: String,
    pub ipv4: Option<String>,
    pub ipv6: Option<String>,
}

pub struct AdapterReading {
    pub luid: u64,
    pub name: String,
    pub send: f64,
    pub receive: f64,
    pub info: Arc<AdapterInfo>,
}

pub struct GpuInfo {
    pub name: String,
    pub driver: Option<String>,
    pub location: Option<String>,
    pub dedicated_total: u64,
    pub shared_total: u64,
}

pub struct GpuReading {
    pub number: usize,
    pub luid: u64,
    pub busiest: Option<f32>,
    pub dedicated_used: Option<u64>,
    pub shared_used: Option<u64>,
    pub info: Arc<GpuInfo>,
}

pub struct Machine {
    pub cpu: CpuReading,
    pub cpu_info: Arc<CpuInfo>,
    pub memory: Option<MemoryReading>,
    pub memory_info: Arc<MemoryInfo>,
    pub disks: Vec<DiskReading>,
    pub adapters: Vec<AdapterReading>,
    pub gpus: Vec<GpuReading>,
}

pub struct MachineReader {
    cpu: Cpu,
    cpu_info: Arc<CpuInfo>,
    memory: Memory,
    memory_info: Arc<MemoryInfo>,
    disks: Disks,
    adapters: Adapters,
    gpus: Gpus,
}

impl MachineReader {
    pub fn open() -> MachineReader {
        MachineReader {
            cpu: Cpu::open(),
            cpu_info: Arc::new(CpuInfo::read()),
            memory: Memory::open(),
            memory_info: Arc::new(MemoryInfo::read()),
            disks: Disks::open(),
            adapters: Adapters::default(),
            gpus: Gpus::open(),
        }
    }

    pub fn read(&mut self, gpu_engines: &HashMap<String, f32>) -> Machine {
        Machine {
            cpu: self.cpu.read(),
            cpu_info: self.cpu_info.clone(),
            memory: self.memory.read(),
            memory_info: self.memory_info.clone(),
            disks: self.disks.read(),
            adapters: self.adapters.read(),
            gpus: self.gpus.read(gpu_engines),
        }
    }
}
