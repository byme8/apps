use std::collections::HashMap;
use std::process::Command;
use std::sync::Arc;

use serde_json::Value;
use sysinfo::{MemoryRefreshKind, RefreshKind, System};

use super::machine::{GpuInfo, GpuReading};

pub struct Gpus {
    adapters: Vec<(u64, Arc<GpuInfo>)>,
}

impl Gpus {
    pub fn open() -> Gpus {
        Gpus {
            adapters: probe_macos_gpus(),
        }
    }

    pub fn read(&mut self, _engines: &HashMap<String, f32>) -> Vec<GpuReading> {
        self.adapters
            .iter()
            .enumerate()
            .map(|(number, (luid, info))| GpuReading {
                number,
                luid: *luid,
                busiest: None,
                dedicated_used: None,
                shared_used: None,
                info: info.clone(),
            })
            .collect()
    }
}

fn probe_macos_gpus() -> Vec<(u64, Arc<GpuInfo>)> {
    let Ok(output) = Command::new("system_profiler")
        .args(["SPDisplaysDataType", "-json"])
        .output()
    else {
        return Vec::new();
    };
    let Ok(root) = serde_json::from_slice::<Value>(&output.stdout) else {
        return Vec::new();
    };
    let Some(list) = root.get("SPDisplaysDataType").and_then(Value::as_array) else {
        return Vec::new();
    };
    let sys = System::new_with_specifics(
        RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()),
    );
    let total_mem = sys.total_memory();
    list.iter()
        .enumerate()
        .filter_map(|(i, item)| {
            let name = item
                .get("sppci_model")
                .or_else(|| item.get("_name"))
                .and_then(Value::as_str)?
                .trim()
                .to_owned();
            if name.is_empty() {
                return None;
            }
            let cores = item.get("sppci_cores").and_then(Value::as_str);
            let metal = item
                .get("spdisplays_mtlgpufamilysupport")
                .and_then(Value::as_str);
            let driver = match (cores, metal) {
                (Some(c), Some(m)) => Some(format!("{c} cores · {m}")),
                (Some(c), None) => Some(format!("{c} cores")),
                (None, Some(m)) => Some(m.to_owned()),
                (None, None) => None,
            };
            let location = item
                .get("sppci_bus")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let info = GpuInfo {
                name,
                driver,
                location,
                dedicated_total: 0,
                shared_total: total_mem,
            };
            Some(((i as u64) + 1, Arc::new(info)))
        })
        .collect()
}
