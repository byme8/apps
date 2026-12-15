use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use windows::Wdk::Graphics::Direct3D::{
    D3DKMT_ADAPTERADDRESS, D3DKMT_CLOSEADAPTER, D3DKMT_OPENADAPTERFROMLUID,
    D3DKMT_QUERYADAPTERINFO, D3DKMT_UMD_DRIVER_VERSION, D3DKMTCloseAdapter,
    D3DKMTOpenAdapterFromLuid, D3DKMTQueryAdapterInfo, KMTQAITYPE_ADAPTERADDRESS,
    KMTQAITYPE_UMD_DRIVER_VERSION, KMTQUERYADAPTERINFOTYPE,
};
use windows::Win32::Foundation::LUID;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
};
use windows::core::w;

use super::machine::{GpuInfo, GpuReading};
use super::pdh::Query;

const DEDICATED: usize = 0;
const SHARED: usize = 1;
const FACTORY_RETRY: Duration = Duration::from_secs(30);

pub struct Gpus {
    adapters: Vec<(u64, Arc<GpuInfo>)>,
    factory: Option<IDXGIFactory1>,
    created: Instant,
    query: Option<Query>,
}

pub(super) fn luid_value(l: LUID) -> u64 {
    (u64::from(l.HighPart as u32) << 32) | u64::from(l.LowPart)
}

fn luid_prefix(luid: u64) -> String {
    format!("luid_0x{:08x}_0x{:08x}", luid >> 32, luid & 0xFFFF_FFFF)
}

fn query_info<T: Default>(adapter: u32, kind: KMTQUERYADAPTERINFOTYPE) -> Option<T> {
    let mut data = T::default();
    let mut query = D3DKMT_QUERYADAPTERINFO {
        hAdapter: adapter,
        Type: kind,
        pPrivateDriverData: (&raw mut data).cast(),
        PrivateDriverDataSize: size_of::<T>() as u32,
    };
    // SAFETY: the adapter is open and the output buffer is writable for the size given.
    unsafe { D3DKMTQueryAdapterInfo(&mut query) }
        .is_ok()
        .then_some(data)
}

fn details(luid: LUID) -> (Option<String>, Option<String>) {
    let mut open = D3DKMT_OPENADAPTERFROMLUID {
        AdapterLuid: luid,
        ..Default::default()
    };
    // SAFETY: `open` is a valid D3DKMT_OPENADAPTERFROMLUID with the LUID set.
    if unsafe { D3DKMTOpenAdapterFromLuid(&mut open) }.is_err() {
        return (None, None);
    }
    let version =
        query_info::<D3DKMT_UMD_DRIVER_VERSION>(open.hAdapter, KMTQAITYPE_UMD_DRIVER_VERSION);
    let address = query_info::<D3DKMT_ADAPTERADDRESS>(open.hAdapter, KMTQAITYPE_ADAPTERADDRESS);
    let close = D3DKMT_CLOSEADAPTER {
        hAdapter: open.hAdapter,
    };
    // SAFETY: the adapter handle came from D3DKMTOpenAdapterFromLuid and is closed once.
    let _ = unsafe { D3DKMTCloseAdapter(&close) };
    let driver = version.map(|v| {
        let v = v.DriverVersion as u64;
        format!(
            "{}.{}.{}.{}",
            v >> 48,
            (v >> 32) & 0xFFFF,
            (v >> 16) & 0xFFFF,
            v & 0xFFFF
        )
    });
    let location = address.map(|a| {
        format!(
            "PCI bus {}, device {}, function {}",
            a.BusNumber, a.DeviceNumber, a.FunctionNumber
        )
    });
    (driver, location)
}

fn factory() -> Option<IDXGIFactory1> {
    // SAFETY: CreateDXGIFactory1 has no preconditions.
    unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }.ok()
}

fn enumerate(factory: Option<&IDXGIFactory1>) -> Vec<(u64, Arc<GpuInfo>)> {
    let Some(factory) = factory else {
        return Vec::new();
    };
    let mut out: Vec<(u64, Arc<GpuInfo>)> = Vec::new();
    let mut index = 0;
    // SAFETY: EnumAdapters1 fails once the index passes the last adapter.
    while let Ok(adapter) = unsafe { factory.EnumAdapters1(index) } {
        index += 1;
        // SAFETY: the adapter is a live DXGI adapter.
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            continue;
        };
        if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
            continue;
        }
        let luid = luid_value(desc.AdapterLuid);
        if out.iter().any(|(l, _)| *l == luid) {
            continue;
        }
        let len = desc
            .Description
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(desc.Description.len());
        let (driver, location) = details(desc.AdapterLuid);
        let info = GpuInfo {
            name: String::from_utf16_lossy(&desc.Description[..len])
                .trim()
                .to_owned(),
            driver,
            location,
            dedicated_total: desc.DedicatedVideoMemory as u64,
            shared_total: desc.SharedSystemMemory as u64,
        };
        out.push((luid, Arc::new(info)));
    }
    out
}

fn sum_for(values: &[(String, f64)], prefix: &str) -> Option<u64> {
    let mut found = false;
    let total: f64 = values
        .iter()
        .filter(|(name, _)| name.to_ascii_lowercase().starts_with(prefix))
        .map(|(_, v)| {
            found = true;
            *v
        })
        .sum();
    found.then_some(total.max(0.0) as u64)
}

impl Gpus {
    pub fn open() -> Gpus {
        let factory = factory();
        Gpus {
            adapters: enumerate(factory.as_ref()),
            factory,
            created: Instant::now(),
            query: Query::open(&[
                w!(r"\GPU Adapter Memory(*)\Dedicated Usage"),
                w!(r"\GPU Adapter Memory(*)\Shared Usage"),
            ]),
        }
    }

    fn refresh(&mut self) {
        let stale = match &self.factory {
            // SAFETY: the factory is a live DXGI factory.
            Some(f) => !unsafe { f.IsCurrent() }.as_bool(),
            None => self.created.elapsed() >= FACTORY_RETRY,
        };
        if !stale {
            return;
        }
        self.factory = factory();
        self.created = Instant::now();
        self.adapters = enumerate(self.factory.as_ref());
    }

    pub fn read(&mut self, engines: &HashMap<String, f32>) -> Vec<GpuReading> {
        self.refresh();
        let mut dedicated = Vec::new();
        let mut shared = Vec::new();
        if let Some(q) = self.query.as_mut()
            && q.collect()
        {
            dedicated = q.array(DEDICATED);
            shared = q.array(SHARED);
        }
        self.adapters
            .iter()
            .enumerate()
            .map(|(number, (luid, info))| {
                let prefix = luid_prefix(*luid);
                let busiest = engines
                    .iter()
                    .filter(|(name, _)| name.starts_with(&prefix))
                    .map(|(_, &v)| v)
                    .reduce(f32::max);
                GpuReading {
                    number,
                    luid: *luid,
                    busiest: busiest.or(Some(0.0)).filter(|_| !engines.is_empty()),
                    dedicated_used: sum_for(&dedicated, &prefix),
                    shared_used: sum_for(&shared, &prefix),
                    info: info.clone(),
                }
            })
            .collect()
    }
}
