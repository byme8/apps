use chrono::{DateTime, Local};
use gpui::{Rgba, SharedString};
use ui_kit_gpui::theme::{palette, size_color};

pub const MISSING: &str = "—";

const MB: f64 = 1024.0 * 1024.0;
const GB: f64 = MB * 1024.0;
const SMALLEST_RATE: f64 = 0.1;
const BITS_PER_BYTE: f64 = 8.0;
const KILOBIT: f64 = 1_000.0;
const MEGABIT: f64 = 1_000_000.0;
const SHOWN_NAMES: usize = 5;

pub struct Value {
    pub number: SharedString,
    pub unit: &'static str,
    pub color: Rgba,
}

fn missing() -> Value {
    Value {
        number: MISSING.into(),
        unit: "",
        color: palette().text_dim,
    }
}

fn colored(number: String, unit: &'static str, zero: bool) -> Value {
    let p = palette();
    Value {
        number: number.into(),
        unit,
        color: if zero { p.text_dim } else { p.text },
    }
}

pub fn cpu(share: Option<f32>) -> Value {
    match share {
        Some(s) => {
            let percent = s * 100.0;
            colored(
                format!("{percent:.1}"),
                "%",
                format!("{percent:.1}") == "0.0",
            )
        }
        None => missing(),
    }
}

pub fn memory(bytes: Option<u64>) -> Value {
    let Some(bytes) = bytes else { return missing() };
    let b = bytes as f64;
    let (number, unit) = if b < GB {
        (format!("{:.1}", b / MB), "MB")
    } else {
        (format!("{:.2}", b / GB), "GB")
    };
    Value {
        number: number.into(),
        unit,
        color: size_color(unit),
    }
}

pub fn gpu_memory(bytes: Option<u64>) -> Value {
    match bytes {
        Some(0) => colored("0".into(), "MB", true),
        b => memory(b),
    }
}

pub fn gpu_memory_total(bytes: Option<u64>) -> String {
    let Some(b) = bytes.map(|b| b as f64) else {
        return String::new();
    };
    if b < GB {
        format!("{:.0} MB", b / MB)
    } else {
        format!("{:.2} GB", b / GB)
    }
}

pub fn disk(rate: Option<f64>) -> Value {
    match rate {
        Some(r) if r <= 0.0 => colored("0".into(), "MB/s", true),
        Some(r) => colored(format!("{:.1}", (r / MB).max(SMALLEST_RATE)), "MB/s", false),
        None => missing(),
    }
}

fn bits(rate: f64) -> (String, &'static str) {
    let bits = rate * BITS_PER_BYTE;
    if bits < MEGABIT {
        (
            format!("{:.1}", (bits / KILOBIT).max(SMALLEST_RATE)),
            "Kbps",
        )
    } else {
        (format!("{:.1}", bits / MEGABIT), "Mbps")
    }
}

pub fn network(rate: Option<f64>) -> Value {
    match rate {
        Some(r) if r <= 0.0 => colored("0".into(), "Kbps", true),
        Some(r) => {
            let (number, unit) = bits(r);
            colored(number, unit, false)
        }
        None => missing(),
    }
}

pub fn network_total(rate: Option<f64>) -> String {
    match rate {
        Some(r) if r <= 0.0 => "0 Kbps".into(),
        Some(r) => {
            let (number, unit) = bits(r);
            format!("{number} {unit}")
        }
        None => String::new(),
    }
}

pub fn gpu_total(share: Option<f32>) -> String {
    share.map(cpu_total).unwrap_or_default()
}

pub fn pid(pid: u32) -> Value {
    Value {
        number: pid.to_string().into(),
        unit: "",
        color: palette().text_dim,
    }
}

const FILETIME_TO_UNIX_SECONDS: u64 = 11_644_473_600;
const FILETIME_TICKS_PER_SECOND: u64 = 10_000_000;

pub fn local_time(filetime: u64) -> Option<DateTime<Local>> {
    if filetime == 0 {
        return None;
    }
    let unix = (filetime / FILETIME_TICKS_PER_SECOND).checked_sub(FILETIME_TO_UNIX_SECONDS)?;
    Some(DateTime::from_timestamp(i64::try_from(unix).ok()?, 0)?.with_timezone(&Local))
}

pub fn started(at: Option<DateTime<Local>>, now: DateTime<Local>) -> Value {
    let Some(at) = at else { return missing() };
    let number = if at.date_naive() == now.date_naive() {
        at.format("%H:%M:%S")
    } else {
        at.format("%b %-d %H:%M")
    };
    Value {
        number: number.to_string().into(),
        unit: "",
        color: palette().text_dim,
    }
}

pub fn started_tooltip(at: DateTime<Local>, now: DateTime<Local>) -> String {
    let started = format!("Started {}", at.format("%-d %b %Y %H:%M:%S"));
    let seconds = (now - at).num_seconds();
    if seconds < 0 {
        return started;
    }
    let (minutes, hours, days) = (seconds / 60, seconds / 3600, seconds / 86_400);
    let age = if minutes == 0 {
        "less than a minute".to_owned()
    } else if hours == 0 {
        format!("{minutes} min")
    } else if days == 0 {
        format!("{hours} h {} min", minutes % 60)
    } else {
        format!("{days} d {} h", hours % 24)
    };
    format!("{started} · {age} ago")
}

pub fn live_line(names: &[&str]) -> String {
    if names.is_empty() {
        return "Matches no running processes. The group will fill when one starts.".to_owned();
    }
    let shown = names[..names.len().min(SHOWN_NAMES)].join(", ");
    let mut line = format!("Matches {}: {shown}", count(names.len()));
    if names.len() > SHOWN_NAMES {
        line.push_str(&format!(" and {} more", names.len() - SHOWN_NAMES));
    }
    line
}

pub fn count(n: usize) -> String {
    if n == 1 {
        "1 process".into()
    } else {
        format!("{n} processes")
    }
}

pub fn cpu_total(share: f32) -> String {
    format!("{:.1} %", share * 100.0)
}

pub fn memory_share(used: u64, total: u64) -> String {
    let share = if total == 0 {
        0.0
    } else {
        used as f64 / total as f64 * 100.0
    };
    format!("{share:.0} %")
}

pub fn disk_total(rate: f64) -> String {
    if rate <= 0.0 {
        "0 MB/s".into()
    } else {
        format!("{:.1} MB/s", (rate / MB).max(SMALLEST_RATE))
    }
}

pub fn status_cpu(share: f32) -> String {
    format!("CPU {:.0} %", share * 100.0)
}

pub fn status_memory(used: u64, total: u64) -> String {
    format!(
        "Memory {:.1} of {:.1} GB",
        used as f64 / GB,
        total as f64 / GB
    )
}
