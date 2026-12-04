#[cfg(windows)]
const UNIX_TO_FILETIME_SECS: i64 = 11_644_473_600;
#[cfg(windows)]
const TICKS_PER_SEC: i64 = 10_000_000;

#[cfg(windows)]
pub fn offset_at(unix_time: i64) -> i64 {
    use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows_sys::Win32::System::Time::{
        FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime,
    };

    fn ticks(ft: &FILETIME) -> i64 {
        (i64::from(ft.dwHighDateTime) << 32) | i64::from(ft.dwLowDateTime)
    }

    let utc_ticks = (unix_time + UNIX_TO_FILETIME_SECS) * TICKS_PER_SEC;
    if utc_ticks < 0 {
        return 0;
    }
    let utc = FILETIME {
        dwLowDateTime: utc_ticks as u32,
        dwHighDateTime: (utc_ticks >> 32) as u32,
    };
    let mut utc_st: SYSTEMTIME = unsafe { std::mem::zeroed() };
    let mut local_st: SYSTEMTIME = unsafe { std::mem::zeroed() };
    let mut local = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    // SAFETY: every pointer refers to a live, properly typed local value, and a null time zone selects the current one.
    let ok = unsafe {
        FileTimeToSystemTime(&utc, &mut utc_st) != 0
            && SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc_st, &mut local_st) != 0
            && SystemTimeToFileTime(&local_st, &mut local) != 0
    };
    if ok {
        (ticks(&local) - utc_ticks) / TICKS_PER_SEC
    } else {
        0
    }
}

#[cfg(not(windows))]
pub fn offset_at(_unix_time: i64) -> i64 {
    0
}
