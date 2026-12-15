use std::sync::Arc;
use std::time::Instant;

use super::machine::{DiskInfo, DiskReading};

pub struct Disks {
    disks: sysinfo::Disks,
    last: Option<Instant>,
}

impl Disks {
    pub fn open() -> Disks {
        Disks {
            disks: sysinfo::Disks::new_with_refreshed_list(),
            last: None,
        }
    }

    pub fn read(&mut self) -> Vec<DiskReading> {
        let now = Instant::now();
        let seconds = self.last.map(|t| (now - t).as_secs_f64()).unwrap_or(0.0);
        self.last = Some(now);
        self.disks.refresh(true);

        let mut out = Vec::new();
        let mut number = 0u32;
        for d in self.disks.list() {
            let mount = d.mount_point().to_string_lossy();
            if mount.starts_with("/System/Volumes/") {
                continue;
            }
            let usage = d.usage();
            let (read, write) = if seconds > 0.0 {
                (
                    usage.read_bytes as f64 / seconds,
                    usage.written_bytes as f64 / seconds,
                )
            } else {
                (0.0, 0.0)
            };
            let name = d.name().to_string_lossy().into_owned();
            let info = Arc::new(DiskInfo {
                model: (!name.is_empty()).then_some(name),
                capacity: Some(d.total_space()).filter(|&n| n > 0),
            });
            out.push(DiskReading {
                number,
                volumes: mount.into_owned(),
                active: if read + write > 0.0 { 1.0 } else { 0.0 },
                read,
                write,
                info,
            });
            number += 1;
        }
        out
    }
}
