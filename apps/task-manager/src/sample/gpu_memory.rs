use windows::Wdk::Graphics::Direct3D::{
    D3DKMT_ADAPTERINFO, D3DKMT_CLOSEADAPTER, D3DKMT_ENUMADAPTERS2, D3DKMT_QUERYSTATISTICS,
    D3DKMT_QUERYSTATISTICS_0, D3DKMT_QUERYSTATISTICS_ADAPTER,
    D3DKMT_QUERYSTATISTICS_PROCESS_SEGMENT, D3DKMT_QUERYSTATISTICS_QUERY_SEGMENT,
    D3DKMT_QUERYSTATISTICS_RESULT, D3DKMT_QUERYSTATISTICS_SEGMENT, D3DKMT_QUERYSTATISTICS_TYPE,
    D3DKMTCloseAdapter, D3DKMTEnumAdapters2, D3DKMTQueryStatistics,
};
use windows::Win32::Foundation::{CloseHandle, HANDLE, LUID};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION};

use super::gpus::luid_value;

const IDLE_PID: u32 = 0;
const SYSTEM_PID: u32 = 4;

#[derive(Clone, Debug)]
pub struct GpuProcessMemory {
    pub pid: u32,
    pub luid: u64,
    pub dedicated: u64,
    pub shared: u64,
}

pub struct Readout {
    pub list: Vec<GpuProcessMemory>,
    pub unreadable: usize,
}

struct Adapter {
    luid: LUID,
    aperture: Vec<bool>,
}

#[derive(Default)]
pub struct Layout {
    enumerated: Vec<u64>,
    adapters: Vec<Adapter>,
}

fn statistics(
    kind: D3DKMT_QUERYSTATISTICS_TYPE,
    luid: LUID,
    process: HANDLE,
    segment: u32,
) -> Option<D3DKMT_QUERYSTATISTICS_RESULT> {
    let request = D3DKMT_QUERYSTATISTICS_QUERY_SEGMENT { SegmentId: segment };
    let union = if kind == D3DKMT_QUERYSTATISTICS_PROCESS_SEGMENT {
        D3DKMT_QUERYSTATISTICS_0 {
            QueryProcessSegment: request,
        }
    } else {
        D3DKMT_QUERYSTATISTICS_0 {
            QuerySegment: request,
        }
    };
    let mut query = D3DKMT_QUERYSTATISTICS {
        Type: kind,
        AdapterLuid: luid,
        hProcess: process,
        Anonymous: union,
        ..Default::default()
    };
    // SAFETY: `query` is a fully initialised D3DKMT_QUERYSTATISTICS that the kernel fills in place;
    // the pointer comes from a mutable borrow, so the write is permitted.
    let status = unsafe { D3DKMTQueryStatistics((&raw mut query).cast_const()) };
    status.is_ok().then_some(query.QueryResult)
}

fn luids() -> Vec<LUID> {
    let mut list = D3DKMT_ENUMADAPTERS2::default();
    // SAFETY: with a null array the call only reports the adapter count.
    if unsafe { D3DKMTEnumAdapters2(&mut list) }.is_err() {
        return Vec::new();
    }
    let mut infos = vec![D3DKMT_ADAPTERINFO::default(); list.NumAdapters as usize];
    list.pAdapters = infos.as_mut_ptr();
    // SAFETY: `infos` holds `NumAdapters` writable entries.
    if unsafe { D3DKMTEnumAdapters2(&mut list) }.is_err() {
        return Vec::new();
    }
    infos.truncate(list.NumAdapters as usize);
    infos
        .iter()
        .map(|info| {
            let close = D3DKMT_CLOSEADAPTER {
                hAdapter: info.hAdapter,
            };
            // SAFETY: D3DKMTEnumAdapters2 opened this handle and it is closed once.
            let _ = unsafe { D3DKMTCloseAdapter(&close) };
            info.AdapterLuid
        })
        .collect()
}

fn segment_count(luid: LUID) -> Option<u32> {
    let info = statistics(D3DKMT_QUERYSTATISTICS_ADAPTER, luid, HANDLE::default(), 0)?;
    // SAFETY: an adapter query fills the AdapterInformation member.
    Some(unsafe { info.AdapterInformation.NbSegments })
}

fn adapter(luid: LUID) -> Option<Adapter> {
    let segments = segment_count(luid)?;
    let aperture = (0..segments)
        .map(|id| {
            statistics(D3DKMT_QUERYSTATISTICS_SEGMENT, luid, HANDLE::default(), id)
                // SAFETY: a segment query fills the SegmentInformation member.
                .is_some_and(|r| unsafe { r.SegmentInformation.Aperture } != 0)
        })
        .collect();
    Some(Adapter { luid, aperture })
}

impl Layout {
    fn refresh(&mut self) -> &[Adapter] {
        let found = luids();
        let mut ids: Vec<u64> = found.iter().map(|&l| luid_value(l)).collect();
        ids.sort_unstable();
        if ids.is_empty() || ids != self.enumerated || self.adapters.len() != ids.len() {
            self.adapters = found.into_iter().filter_map(adapter).collect();
            self.enumerated = ids;
        } else {
            for cached in &mut self.adapters {
                if segment_count(cached.luid) != u32::try_from(cached.aperture.len()).ok()
                    && let Some(rebuilt) = adapter(cached.luid)
                {
                    *cached = rebuilt;
                }
            }
        }
        &self.adapters
    }
}

fn process_usage(process: HANDLE, adapter: &Adapter) -> Option<(u64, u64)> {
    let (mut dedicated, mut shared) = (0, 0);
    let mut answered = false;
    for (id, &aperture) in adapter.aperture.iter().enumerate() {
        let kind = D3DKMT_QUERYSTATISTICS_PROCESS_SEGMENT;
        let Some(r) = statistics(kind, adapter.luid, process, id as u32) else {
            continue;
        };
        answered = true;
        // SAFETY: a process segment query fills the ProcessSegmentInformation member.
        let bytes = unsafe { r.ProcessSegmentInformation.BytesCommitted };
        if aperture {
            shared += bytes;
        } else {
            dedicated += bytes;
        }
    }
    (answered || adapter.aperture.is_empty()).then_some((dedicated, shared))
}

pub fn read(layout: &mut Layout, pids: &[u32]) -> Option<Readout> {
    let adapters = layout.refresh();
    if adapters.is_empty() {
        return None;
    }
    let mut list = Vec::new();
    let mut unreadable = 0;
    for &pid in pids {
        // The graphics kernel answers a limited-information handle with STATUS_INVALID_PARAMETER.
        // SAFETY: OpenProcess has no memory preconditions; the handle is closed below.
        let opened = unsafe { OpenProcess(PROCESS_QUERY_INFORMATION, false, pid) };
        let mut known = false;
        if let Ok(process) = opened {
            for adapter in adapters {
                if let Some((dedicated, shared)) = process_usage(process, adapter) {
                    known = true;
                    list.push(GpuProcessMemory {
                        pid,
                        luid: luid_value(adapter.luid),
                        dedicated,
                        shared,
                    });
                }
            }
            // SAFETY: `process` came from OpenProcess and is closed once.
            let _ = unsafe { CloseHandle(process) };
        }
        if !known && pid != IDLE_PID && pid != SYSTEM_PID {
            unreadable += 1;
        }
    }
    Some(Readout { list, unreadable })
}
