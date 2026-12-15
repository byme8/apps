mod app_menu;
mod app_sources;
mod apps;
mod apps_view;
mod detail;
mod figure_grid;
mod figures;
mod gpu_view;
mod legend;
mod legend_keys;
mod legend_row;
mod list;
mod units;

use std::collections::{HashMap, HashSet, VecDeque};

use gpui::ScrollHandle;

use crate::sample::Machine;

pub const WINDOW: f64 = 60.0;
const LEAD_SLACK: f64 = 1.5;
const BITS_PER_BYTE: f64 = 8.0;
const FULL: f64 = 100.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DeviceKey {
    Cpu,
    Memory,
    Disk(u32),
    Adapter(u64),
    Gpu(u64),
}

type Points = VecDeque<(f64, [f64; 3])>;

fn prune<T>(points: &mut VecDeque<(f64, T)>, t: f64, lead: f64) {
    while points.get(1).is_some_and(|p| t - p.0 >= WINDOW) {
        points.pop_front();
    }
    let next = points.get(1).map(|p| p.0);
    if points.front().is_some_and(|p| {
        t - p.0 >= WINDOW && (t - p.0 >= WINDOW + lead || next.is_none_or(|n| n - p.0 >= lead))
    }) {
        points.pop_front();
    }
}

pub struct Perf {
    pub selected: DeviceKey,
    pub devices: Vec<DeviceKey>,
    pub machine: Option<Machine>,
    pub now: f64,
    pub scroll: ScrollHandle,
    pub detail_scroll: ScrollHandle,
    pub apps: HashMap<u64, apps::Apps>,
    pub ram_apps: apps::Apps,
    pub cpu_apps: apps::Apps,
    pub gpu_memory_missing: bool,
    pub legend_hover: Option<apps::BandKey>,
    pub legend_selected: Option<apps::BandKey>,
    pub expanded: HashSet<apps::BandKey>,
    history: HashMap<DeviceKey, Points>,
    cores: Vec<VecDeque<(f64, f64)>>,
    lead: f64,
}

fn values(key: DeviceKey, m: &Machine) -> Option<[f64; 3]> {
    let share = |v: f32| f64::from(v) * FULL;
    Some(match key {
        DeviceKey::Cpu => [share(m.cpu.total?), 0.0, 0.0],
        DeviceKey::Memory => {
            let r = m.memory.as_ref()?;
            let used = r.total.saturating_sub(r.available) as f64;
            [used / r.total.max(1) as f64 * FULL, 0.0, 0.0]
        }
        DeviceKey::Disk(n) => {
            let d = m.disks.iter().find(|d| d.number == n)?;
            [share(d.active), d.read, d.write]
        }
        DeviceKey::Adapter(l) => {
            let a = m.adapters.iter().find(|a| a.luid == l)?;
            [a.send * BITS_PER_BYTE, a.receive * BITS_PER_BYTE, 0.0]
        }
        DeviceKey::Gpu(l) => {
            let g = m.gpus.iter().find(|g| g.luid == l)?;
            [
                share(g.busiest?),
                g.dedicated_used.unwrap_or(0) as f64,
                g.shared_used.unwrap_or(0) as f64,
            ]
        }
    })
}

fn devices(m: &Machine) -> Vec<DeviceKey> {
    let mut devices = vec![DeviceKey::Cpu, DeviceKey::Memory];
    devices.extend(m.disks.iter().map(|d| DeviceKey::Disk(d.number)));
    devices.extend(m.adapters.iter().map(|a| DeviceKey::Adapter(a.luid)));
    devices.extend(m.gpus.iter().map(|g| DeviceKey::Gpu(g.luid)));
    devices
}

impl Perf {
    pub fn new() -> Perf {
        Perf {
            selected: DeviceKey::Cpu,
            devices: vec![DeviceKey::Cpu, DeviceKey::Memory],
            machine: None,
            now: 0.0,
            scroll: ScrollHandle::new(),
            detail_scroll: ScrollHandle::new(),
            apps: HashMap::new(),
            ram_apps: apps::Apps::default(),
            cpu_apps: apps::Apps::new(units::Unit::Percent),
            gpu_memory_missing: false,
            legend_hover: None,
            legend_selected: None,
            expanded: HashSet::new(),
            history: HashMap::new(),
            cores: Vec::new(),
            lead: 0.0,
        }
    }

    pub fn set_interval(&mut self, interval: Option<std::time::Duration>) {
        self.lead = interval.map_or(0.0, |d| d.as_secs_f64() * LEAD_SLACK);
    }

    pub fn publish(&mut self, machine: Machine) {
        self.devices = devices(&machine);
        if !self.devices.contains(&self.selected) {
            self.select(DeviceKey::Cpu);
        }
        self.machine = Some(machine);
    }

    pub fn record(&mut self, t: f64, machine: Machine) {
        let devices = devices(&machine);
        self.history.retain(|k, _| devices.contains(k));
        for &key in &devices {
            if let Some(v) = values(key, &machine) {
                self.history.entry(key).or_default().push_back((t, v));
            }
        }
        for points in self.history.values_mut() {
            prune(points, t, self.lead);
        }
        if !machine.cpu.cores.is_empty() {
            self.cores
                .resize_with(machine.cpu.cores.len(), VecDeque::new);
        }
        for (core, &v) in self.cores.iter_mut().zip(&machine.cpu.cores) {
            core.push_back((t, f64::from(v) * FULL));
            prune(core, t, self.lead);
        }
        if !devices.contains(&self.selected) {
            self.select(DeviceKey::Cpu);
        }
        self.devices = devices;
        self.machine = Some(machine);
        self.now = t;
    }

    pub fn series(&self, key: DeviceKey, slot: usize) -> Vec<(f64, f64)> {
        self.history
            .get(&key)
            .map(|p| p.iter().map(|(t, v)| (*t, v[slot])).collect())
            .unwrap_or_default()
    }

    pub fn latest(&self, key: DeviceKey) -> Option<[f64; 3]> {
        self.history.get(&key)?.back().map(|p| p.1)
    }

    pub fn core_series(&self) -> Vec<Vec<(f64, f64)>> {
        self.cores
            .iter()
            .map(|c| c.iter().copied().collect())
            .collect()
    }

    pub fn select(&mut self, key: DeviceKey) {
        if key != self.selected {
            self.legend_hover = None;
            self.legend_selected = None;
            self.expanded.clear();
            self.detail_scroll.set_offset(Default::default());
        }
        self.selected = key;
    }

    pub fn step(&mut self, by: isize) -> bool {
        let Some(i) = self.devices.iter().position(|&k| k == self.selected) else {
            return false;
        };
        let next = (i as isize + by).clamp(0, self.devices.len() as isize - 1) as usize;
        self.select(self.devices[next]);
        self.scroll.scroll_to_item(next);
        next != i
    }
}
