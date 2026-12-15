pub fn date(time: i64) -> String {
    format!("{} {}", day(time), &time_of_day(time)[..5])
}

pub fn day(time: i64) -> String {
    let t = time + crate::git::clock::offset_at(time);
    let (y, m, d) = civil(t.div_euclid(86_400));
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn time_of_day(time: i64) -> String {
    let secs = (time + crate::git::clock::offset_at(time)).rem_euclid(86_400);
    let (h, m, s) = (secs / 3600, secs % 3600 / 60, secs % 60);
    format!("{h:02}:{m:02}:{s:02}")
}

fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

pub fn count(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn commits(n: usize) -> String {
    if n == 1 {
        "1 commit".into()
    } else {
        format!("{} commits", count(n))
    }
}

pub fn steps(n: usize) -> String {
    match n {
        1 => "1 step".into(),
        n => format!("{} steps", count(n)),
    }
}

pub fn files(n: usize) -> String {
    if n == 1 {
        "1 file".into()
    } else {
        format!("{} files", count(n))
    }
}

pub fn bytes(n: u64) -> String {
    const KB: f64 = 1024.0;
    let n_f = n as f64;
    if n_f < KB {
        format!("{n} B")
    } else if n_f < KB * KB {
        format!("{:.1} KB", n_f / KB)
    } else {
        format!("{:.1} MB", n_f / (KB * KB))
    }
}

pub fn short(hash: &str) -> &str {
    &hash[..hash.len().min(8)]
}
