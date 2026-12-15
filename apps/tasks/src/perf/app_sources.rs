use std::collections::HashMap;

use gpui::SharedString;

use crate::sample::{GpuProcessMemory, Process};

use super::apps::{Apps, BandKey, Reading};
use super::units::Unit;
use super::{DeviceKey, Perf};

impl Perf {
    pub fn record_apps(
        &mut self,
        t: f64,
        memory: Option<Vec<GpuProcessMemory>>,
        processes: &[Process],
    ) {
        let ram = processes
            .iter()
            .filter_map(|p| {
                Some(Reading {
                    pid: p.id.pid,
                    name: p.name.clone(),
                    value: p.memory?,
                    extra: None,
                })
            })
            .collect();
        let unreadable = processes.iter().filter(|p| p.memory.is_none()).count();
        self.ram_apps.record(t, self.lead, ram, unreadable);
        let cpu = processes
            .iter()
            .filter_map(|p| {
                Some(Reading {
                    pid: p.id.pid,
                    name: p.name.clone(),
                    value: Unit::from_share(p.cpu?),
                    extra: None,
                })
            })
            .collect();
        let unreadable = processes.iter().filter(|p| p.cpu.is_none()).count();
        self.cpu_apps.record(t, self.lead, cpu, unreadable);
        self.record_gpu_apps(t, memory, processes);
        self.drop_stale_hover();
    }

    fn record_gpu_apps(
        &mut self,
        t: f64,
        memory: Option<Vec<GpuProcessMemory>>,
        processes: &[Process],
    ) {
        self.gpu_memory_missing = memory.is_none();
        let Some(machine) = self.machine.as_ref() else {
            return;
        };
        let gpus: Vec<u64> = machine.gpus.iter().map(|g| g.luid).collect();
        self.apps.retain(|l, _| gpus.contains(l));
        let Some(memory) = memory else {
            self.apps.clear();
            return;
        };
        let names: HashMap<u32, SharedString> = processes
            .iter()
            .map(|p| (p.id.pid, p.name.clone()))
            .collect();
        for luid in gpus {
            let list = memory
                .iter()
                .filter(|m| m.luid == luid)
                .map(|m| Reading {
                    pid: m.pid,
                    name: names
                        .get(&m.pid)
                        .cloned()
                        .unwrap_or_else(|| m.pid.to_string().into()),
                    value: m.dedicated,
                    extra: Some(m.shared),
                })
                .collect();
            let lead = self.lead;
            self.apps.entry(luid).or_default().record(t, lead, list, 0);
        }
    }

    pub fn shown_apps(&self) -> Option<&Apps> {
        match self.selected {
            DeviceKey::Gpu(luid) => self.apps.get(&luid),
            DeviceKey::Memory => Some(&self.ram_apps),
            DeviceKey::Cpu => Some(&self.cpu_apps),
            _ => None,
        }
    }

    fn drop_stale_hover(&mut self) {
        let live = self.shown_apps().is_some_and(|a| {
            self.legend_hover.as_ref().is_some_and(|k| match k {
                BandKey::Other => true,
                BandKey::App(n) => a.bands.contains(n),
            })
        });
        if !live {
            self.legend_hover = None;
        }
    }
}
