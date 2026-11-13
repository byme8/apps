const KILO: f64 = 1000.0;
const KIB: f64 = 1024.0;
const BIT_UNITS: [&str; 4] = ["bps", "Kbps", "Mbps", "Gbps"];
const BYTE_UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

fn number(v: f64) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

fn scaled(v: f64, base: f64, units: &[&'static str]) -> (String, &'static str) {
    let mut v = v.max(0.0);
    let mut i = 0;
    while v >= base && i + 1 < units.len() {
        v /= base;
        i += 1;
    }
    (number(v), units[i])
}

pub fn percent(v: f64) -> String {
    format!("{v:.1} %")
}

pub fn percent_top(v: f64) -> String {
    format!("{v:.0} %")
}

fn short_bits(v: f64) -> (String, &'static str) {
    let mut v = v.max(0.0) / KILO;
    let mut i = 1;
    while v >= KILO && i + 1 < BIT_UNITS.len() {
        v /= KILO;
        i += 1;
    }
    let n = if v == 0.0 {
        "0".to_owned()
    } else if v >= 99.95 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    };
    (n, BIT_UNITS[i])
}

pub fn send_receive(send: f64, receive: f64) -> String {
    let ((s, su), (r, ru)) = (short_bits(send), short_bits(receive));
    if su == ru {
        format!("S: {s} R: {r} {ru}")
    } else {
        format!("S: {s} {su} R: {r} {ru}")
    }
}

pub fn whole_percent(v: f64) -> (String, &'static str) {
    (format!("{v:.0}"), "%")
}

pub fn bits(v: f64) -> (String, &'static str) {
    scaled(v, KILO, &BIT_UNITS)
}

pub fn bits_text(v: f64) -> String {
    let (n, u) = bits(v);
    format!("{n} {u}")
}

pub fn bytes(v: f64) -> (String, &'static str) {
    scaled(v, KIB, &BYTE_UNITS)
}

pub fn bytes_text(v: f64) -> String {
    let (n, u) = bytes(v);
    format!("{n} {u}")
}

pub fn rate_text(v: f64) -> String {
    let (n, u) = bytes(v);
    format!("{n} {u}/s")
}

pub fn ghz(mhz: f64) -> (String, &'static str) {
    (format!("{:.2}", mhz / KILO), "GHz")
}

pub fn uptime(seconds: u64) -> String {
    let (d, h, m, s) = (
        seconds / 86_400,
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60,
    );
    format!("{d}:{h:02}:{m:02}:{s:02}")
}
