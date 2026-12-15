use sysinfo::{MemoryRefreshKind, RefreshKind, System};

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
    sys: System,
}

impl Memory {
    pub fn open() -> Memory {
        let sys = System::new_with_specifics(
            RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()),
        );
        Memory { sys }
    }

    pub fn read(&mut self) -> Option<MemoryReading> {
        self.sys.refresh_memory();
        let total = self.sys.total_memory();
        let available = self.sys.available_memory();
        let used = self.sys.used_memory();
        let swap_total = self.sys.total_swap();
        let swap_used = self.sys.used_swap();
        Some(MemoryReading {
            total,
            available,
            committed: Some(used.saturating_add(swap_used)),
            commit_limit: Some(total.saturating_add(swap_total)),
            cached: None,
            paged: None,
            nonpaged: None,
        })
    }
}

impl MemoryInfo {
    pub fn read() -> MemoryInfo {
        let sys = System::new_with_specifics(
            RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()),
        );
        MemoryInfo {
            installed: Some(sys.total_memory()).filter(|&n| n > 0),
            speed: None,
            slots: None,
        }
    }
}
