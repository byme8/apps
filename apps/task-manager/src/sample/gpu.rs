use std::collections::{HashMap, HashSet};

use windows::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE,
    PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery,
    PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};
use windows::core::{PCWSTR, w};

use super::Identity;
pub use super::gpu_memory::GpuProcessMemory;
use super::gpu_memory::Layout;

const COUNTER: PCWSTR = w!(r"\GPU Engine(*)\Utilization Percentage");
const SUCCESS: u32 = 0;
const FULL: f64 = 100.0;
const READ_ATTEMPTS: usize = 3;
const FAILURES_BEFORE_CLEAR: u32 = 3;

#[derive(Default)]
pub struct GpuSample {
    pub per_pid: HashMap<u32, f32>,
    pub per_adapter: HashMap<String, f32>,
    pub busiest: f32,
    pub memory: Option<Vec<GpuProcessMemory>>,
    pub memory_unreadable: usize,
}

pub struct Gpu {
    layout: Layout,
    kept: Option<(Vec<(Identity, GpuProcessMemory)>, usize)>,
    memory_failures: u32,
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
    items: Vec<u64>,
}

// SAFETY: the PDH handles are only used through `&mut Gpu`, so by one thread at a time.
unsafe impl Send for Gpu {}

impl Drop for Gpu {
    fn drop(&mut self) {
        // SAFETY: the query came from PdhOpenQueryW and is closed once, here.
        unsafe { PdhCloseQuery(self.query) };
    }
}

pub struct EngineKey<'a> {
    pub pid: u32,
    pub adapter: &'a str,
    pub engine: u32,
    pub kind: &'a str,
}

pub fn engine_key(instance: &str) -> Option<EngineKey<'_>> {
    let rest = instance.strip_prefix("pid_")?;
    let (pid, rest) = rest.split_once('_')?;
    let (adapter, tail) = rest.split_once("_eng_")?;
    let (engine, kind) = tail.split_once("_engtype_")?;
    Some(EngineKey {
        pid: pid.parse().ok()?,
        adapter,
        engine: engine.parse().ok()?,
        kind,
    })
}

impl Gpu {
    pub fn open() -> Option<Gpu> {
        let mut query = PDH_HQUERY::default();
        // SAFETY: `query` is a valid out-pointer.
        if unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut query) } != SUCCESS {
            return None;
        }
        let mut gpu = Gpu {
            layout: Layout::default(),
            kept: None,
            memory_failures: 0,
            query,
            counter: PDH_HCOUNTER::default(),
            items: Vec::new(),
        };
        // SAFETY: the query is open and the counter field is a valid out-pointer.
        if unsafe { PdhAddEnglishCounterW(gpu.query, COUNTER, 0, &mut gpu.counter) } != SUCCESS {
            return None;
        }
        gpu.collect();
        Some(gpu)
    }

    fn collect(&mut self) -> bool {
        // SAFETY: the query is open.
        unsafe { PdhCollectQueryData(self.query) == SUCCESS }
    }

    pub fn read(&mut self, ids: &[Identity]) -> GpuSample {
        let mut out = GpuSample::default();
        let pids: Vec<u32> = ids.iter().map(|i| i.pid).collect();
        match super::gpu_memory::read(&mut self.layout, &pids) {
            Some(m) => {
                self.memory_failures = 0;
                let by_pid: HashMap<u32, Identity> = ids.iter().map(|i| (i.pid, *i)).collect();
                let list = m
                    .list
                    .into_iter()
                    .filter_map(|e| by_pid.get(&e.pid).map(|&id| (id, e)))
                    .collect();
                self.kept = Some((list, m.unreadable));
            }
            None => {
                self.memory_failures = self.memory_failures.saturating_add(1);
                if self.memory_failures >= FAILURES_BEFORE_CLEAR {
                    self.kept = None;
                }
            }
        }
        if let Some((list, unreadable)) = &mut self.kept {
            let alive: HashSet<Identity> = ids.iter().copied().collect();
            list.retain(|(id, _)| alive.contains(id));
            out.memory = Some(list.iter().map(|(_, e)| e.clone()).collect());
            out.memory_unreadable = *unreadable;
        }
        if !self.collect() {
            return out;
        }
        let values = self.values();
        let mut engines: HashMap<(u32, &str, &str), f64> = HashMap::new();
        let mut machine: HashMap<(&str, u32), f64> = HashMap::new();
        for (name, value) in &values {
            if let Some(key) = engine_key(name) {
                *engines.entry((key.pid, key.adapter, key.kind)).or_default() += value;
                *machine.entry((key.adapter, key.engine)).or_default() += value;
            }
        }
        for ((pid, ..), value) in engines {
            let share = (value.min(FULL) / FULL) as f32;
            let slot = out.per_pid.entry(pid).or_default();
            *slot = slot.max(share);
        }
        for ((adapter, _), &value) in &machine {
            let share = (value.min(FULL) / FULL) as f32;
            let slot = out
                .per_adapter
                .entry(adapter.to_ascii_lowercase())
                .or_default();
            *slot = slot.max(share);
        }
        out.busiest = (machine.into_values().fold(0.0, f64::max).min(FULL) / FULL) as f32;
        out
    }

    pub fn values(&mut self) -> Vec<(String, f64)> {
        for _ in 0..READ_ATTEMPTS {
            let mut bytes = (self.items.len() * 8) as u32;
            let mut count = 0u32;
            let buffer = (bytes > 0).then(|| self.items.as_mut_ptr().cast());
            // SAFETY: `items` is writable for `bytes` bytes; with no buffer PDH only reports the size.
            let status = unsafe {
                PdhGetFormattedCounterArrayW(
                    self.counter,
                    PDH_FMT_DOUBLE,
                    &mut bytes,
                    &mut count,
                    buffer,
                )
            };
            if status == PDH_MORE_DATA {
                self.items.resize((bytes as usize).div_ceil(8), 0);
                continue;
            }
            if status != SUCCESS {
                return Vec::new();
            }
            let base = self.items.as_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            return (0..count as usize)
                .filter_map(|i| {
                    // SAFETY: PDH wrote `count` items at the start of the 8-byte aligned buffer.
                    let item = unsafe { &*base.add(i) };
                    let status = item.FmtValue.CStatus;
                    if status != PDH_CSTATUS_VALID_DATA && status != PDH_CSTATUS_NEW_DATA {
                        return None;
                    }
                    // SAFETY: PDH_FMT_DOUBLE was requested, so the union holds a double.
                    let value = unsafe { item.FmtValue.Anonymous.doubleValue };
                    // SAFETY: the name is a NUL-terminated string inside the same buffer.
                    let name = unsafe { item.szName.to_string() }.ok()?;
                    Some((name, value))
                })
                .collect();
        }
        Vec::new()
    }
}
