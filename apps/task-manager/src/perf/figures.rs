use crate::format::MISSING;
use crate::sample::Machine;

use super::DeviceKey;
use super::units::{bits, bytes, ghz, send_receive, uptime, whole_percent};

pub struct Figure {
    pub label: &'static str,
    pub number: String,
    pub unit: &'static str,
    pub live: bool,
    pub wide: bool,
}

fn fig(label: &'static str, live: bool, value: Option<(String, &'static str)>) -> Figure {
    let (number, unit) = value.unwrap_or_else(|| (MISSING.into(), ""));
    Figure {
        label,
        number,
        unit,
        live,
        wide: false,
    }
}

fn text_fig(label: &'static str, value: Option<String>) -> Figure {
    Figure {
        wide: true,
        ..fig(label, false, value.map(|v| (v, "")))
    }
}

fn plain(v: Option<impl ToString>) -> Option<(String, &'static str)> {
    v.map(|v| (v.to_string(), ""))
}

fn size(v: Option<u64>) -> Option<(String, &'static str)> {
    v.map(|b| bytes(b as f64))
}

pub(super) fn used_of(used: Option<u64>, total: Option<u64>) -> Option<(String, &'static str)> {
    let (u, t) = (used?, total?);
    let (total, unit) = bytes(t as f64);
    let scale = t as f64 / total.parse::<f64>().ok().filter(|&v| v > 0.0)?;
    Some((format!("{:.1} / {total}", u as f64 / scale), unit))
}

fn rate(v: f64) -> (String, &'static str) {
    let (n, u) = bytes(v);
    (
        n,
        match u {
            "B" => "B/s",
            "KB" => "KB/s",
            "MB" => "MB/s",
            "GB" => "GB/s",
            _ => "TB/s",
        },
    )
}

pub fn name(key: DeviceKey, m: Option<&Machine>) -> String {
    match key {
        DeviceKey::Cpu => "CPU".into(),
        DeviceKey::Memory => "Memory".into(),
        DeviceKey::Disk(n) => match m.and_then(|m| m.disks.iter().find(|d| d.number == n)) {
            Some(d) if !d.volumes.is_empty() => format!("Disk {n} ({})", d.volumes),
            _ => format!("Disk {n}"),
        },
        DeviceKey::Adapter(l) => m
            .and_then(|m| m.adapters.iter().find(|a| a.luid == l))
            .map_or_else(|| "Network".into(), |a| a.name.clone()),
        DeviceKey::Gpu(l) => m
            .and_then(|m| m.gpus.iter().find(|g| g.luid == l))
            .map_or_else(|| "GPU".into(), |g| format!("GPU {}", g.number)),
    }
}

pub fn model(key: DeviceKey, m: &Machine) -> Option<String> {
    match key {
        DeviceKey::Cpu => m.cpu_info.model.clone(),
        DeviceKey::Memory => None,
        DeviceKey::Disk(n) => m.disks.iter().find(|d| d.number == n)?.info.model.clone(),
        DeviceKey::Adapter(l) => Some(
            m.adapters
                .iter()
                .find(|a| a.luid == l)?
                .info
                .description
                .clone(),
        ),
        DeviceKey::Gpu(l) => Some(m.gpus.iter().find(|g| g.luid == l)?.info.name.clone()),
    }
}

pub fn line(key: DeviceKey, latest: Option<[f64; 3]>, m: Option<&Machine>) -> String {
    let Some(v) = latest else {
        return MISSING.into();
    };
    match key {
        DeviceKey::Cpu => match m.and_then(|m| m.cpu.speed_mhz) {
            Some(mhz) => format!("{:.0} % · {:.1} GHz", v[0], mhz / 1000.0),
            None => format!("{:.0} %", v[0]),
        },
        DeviceKey::Memory => match m.and_then(|m| m.memory.as_ref()) {
            Some(r) => {
                let gb = |b: u64| b as f64 / (1024.0 * 1024.0 * 1024.0);
                let used = r.total.saturating_sub(r.available);
                format!("{:.1} of {:.1} GB ({:.0} %)", gb(used), gb(r.total), v[0])
            }
            None => MISSING.into(),
        },
        DeviceKey::Adapter(_) => send_receive(v[0], v[1]),
        DeviceKey::Disk(_) | DeviceKey::Gpu(_) => format!("{:.0} %", v[0]),
    }
}

pub fn figures(key: DeviceKey, latest: Option<[f64; 3]>, m: &Machine) -> Vec<Figure> {
    let first = latest.map(|v| whole_percent(v[0]));
    match key {
        DeviceKey::Cpu => {
            let (c, i) = (&m.cpu, &m.cpu_info);
            vec![
                fig("Utilisation", true, first),
                fig("Speed", true, c.speed_mhz.map(ghz)),
                fig("Processes", true, plain(c.processes)),
                fig("Threads", true, plain(c.threads)),
                fig("Handles", true, plain(c.handles)),
                fig("Up time", true, Some((uptime(c.uptime_seconds), ""))),
                fig("Base speed", false, i.base_mhz.map(|v| ghz(f64::from(v)))),
                fig("Sockets", false, plain(i.sockets)),
                fig("Cores", false, plain(i.cores)),
                fig("Logical processors", false, plain(Some(i.logical))),
            ]
        }
        DeviceKey::Memory => {
            let r = m.memory.as_ref();
            let i = &m.memory_info;
            vec![
                fig(
                    "In use",
                    true,
                    size(r.map(|r| r.total.saturating_sub(r.available))),
                ),
                fig("Available", true, size(r.map(|r| r.available))),
                fig(
                    "Committed",
                    true,
                    used_of(r.and_then(|r| r.committed), r.and_then(|r| r.commit_limit)),
                ),
                fig("Cached", true, size(r.and_then(|r| r.cached))),
                fig("Paged pool", true, size(r.and_then(|r| r.paged))),
                fig("Non-paged pool", true, size(r.and_then(|r| r.nonpaged))),
                fig("Total", false, size(i.installed.or(r.map(|r| r.total)))),
                fig("Speed", false, i.speed.map(|s| (s.to_string(), "MT/s"))),
                fig(
                    "Slots used",
                    false,
                    i.slots.map(|(u, t)| (format!("{u} of {t}"), "")),
                ),
            ]
        }
        DeviceKey::Disk(n) => {
            let d = m.disks.iter().find(|d| d.number == n);
            vec![
                fig("Active time", true, first),
                fig("Read speed", true, latest.map(|v| rate(v[1]))),
                fig("Write speed", true, latest.map(|v| rate(v[2]))),
                fig("Capacity", false, size(d.and_then(|d| d.info.capacity))),
                text_fig(
                    "Volumes",
                    d.filter(|d| !d.volumes.is_empty())
                        .map(|d| d.volumes.clone()),
                ),
            ]
        }
        DeviceKey::Adapter(l) => {
            let a = m.adapters.iter().find(|a| a.luid == l);
            vec![
                fig("Send", true, latest.map(|v| bits(v[0]))),
                fig("Receive", true, latest.map(|v| bits(v[1]))),
                text_fig("Adapter name", a.map(|a| a.info.description.clone())),
                text_fig("Connection type", a.map(|a| a.info.connection.clone())),
                text_fig("IPv4 address", a.and_then(|a| a.info.ipv4.clone())),
                text_fig("IPv6 address", a.and_then(|a| a.info.ipv6.clone())),
            ]
        }
        DeviceKey::Gpu(l) => {
            let g = m.gpus.iter().find(|g| g.luid == l);
            vec![
                fig("Utilisation", true, first),
                fig(
                    "Dedicated GPU memory",
                    true,
                    used_of(
                        g.and_then(|g| g.dedicated_used),
                        g.map(|g| g.info.dedicated_total),
                    ),
                ),
                fig(
                    "Shared GPU memory",
                    true,
                    used_of(
                        g.and_then(|g| g.shared_used),
                        g.map(|g| g.info.shared_total),
                    ),
                ),
                text_fig("Driver version", g.and_then(|g| g.info.driver.clone())),
                text_fig("Physical location", g.and_then(|g| g.info.location.clone())),
            ]
        }
    }
}
