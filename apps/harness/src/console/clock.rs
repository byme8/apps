use std::time::{SystemTime, UNIX_EPOCH};

use ui_kit_gpui::snapshot;

#[repr(C)]
#[derive(Default)]
struct Tm {
    sec: i32,
    min: i32,
    hour: i32,
    mday: i32,
    mon: i32,
    year: i32,
    wday: i32,
    yday: i32,
    isdst: i32,
    #[cfg(not(target_os = "windows"))]
    gmtoff: std::ffi::c_long,
    #[cfg(not(target_os = "windows"))]
    zone: usize,
}

#[cfg(target_os = "windows")]
unsafe extern "C" {
    fn _localtime64_s(tm: *mut Tm, time: *const i64) -> i32;
}

#[cfg(not(target_os = "windows"))]
unsafe extern "C" {
    fn localtime_r(time: *const i64, tm: *mut Tm) -> *mut Tm;
}

const PICTURED: &str = "10:00:00";

pub fn now() -> String {
    if snapshot::requested() {
        return PICTURED.to_string();
    }
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let seconds = since.map_or(0, |since| since.as_secs().cast_signed());
    let mut tm = Tm::default();
    #[cfg(target_os = "windows")]
    // SAFETY: both pointers refer to live locals of the layout the CRT expects.
    let read = unsafe { _localtime64_s(&raw mut tm, &raw const seconds) } == 0;
    #[cfg(not(target_os = "windows"))]
    // SAFETY: both pointers refer to live locals; `Tm` matches the 64-bit libc `struct tm`.
    let read = !unsafe { localtime_r(&raw const seconds, &raw mut tm) }.is_null();
    if read {
        format!("{:02}:{:02}:{:02}", tm.hour, tm.min, tm.sec)
    } else {
        String::new()
    }
}
