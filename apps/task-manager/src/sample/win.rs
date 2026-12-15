use gpui::SharedString;
use windows::Wdk::System::Threading::{NtQueryInformationProcess, ProcessCommandLineInformation};
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, UNICODE_STRING};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{
    GetSystemTimes, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::core::PWSTR;

pub fn unicode(s: &UNICODE_STRING) -> String {
    if s.Buffer.is_null() || s.Length == 0 {
        return String::new();
    }
    // SAFETY: a non-null UNICODE_STRING buffer holds `Length` bytes of UTF-16.
    let units = unsafe { std::slice::from_raw_parts(s.Buffer.0, s.Length as usize / 2) };
    String::from_utf16_lossy(units)
}

fn ticks(t: FILETIME) -> u64 {
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}

pub fn system_times() -> Result<(u64, u64), String> {
    let (mut idle, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: the three out-pointers are valid for the call.
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }
        .map_err(|e| format!("the CPU time could not be read: {}", e.message()))?;
    Ok((ticks(idle), ticks(kernel) + ticks(user)))
}

pub fn memory() -> Result<(u64, u64), String> {
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: `status` is a valid MEMORYSTATUSEX with dwLength set, as the API requires.
    unsafe { GlobalMemoryStatusEx(&mut status) }
        .map_err(|e| format!("the memory use could not be read: {}", e.message()))?;
    Ok((
        status.ullTotalPhys - status.ullAvailPhys,
        status.ullTotalPhys,
    ))
}

pub fn read_details(pid: u32) -> (SharedString, SharedString) {
    // SAFETY: OpenProcess has no memory preconditions; the handle is closed below.
    let Ok(handle) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else {
        return Default::default();
    };
    let details = (image_path(handle).into(), command_line(handle).into());
    // SAFETY: `handle` came from OpenProcess and is closed once.
    let _ = unsafe { CloseHandle(handle) };
    details
}

fn image_path(handle: HANDLE) -> String {
    let mut buf = vec![0u16; 1024];
    let mut len = buf.len() as u32;
    // SAFETY: `buf` holds `len` UTF-16 units and the call writes at most that many.
    match unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
    } {
        Ok(()) => String::from_utf16_lossy(&buf[..len as usize]),
        Err(_) => String::new(),
    }
}

fn command_line(handle: HANDLE) -> String {
    let mut buf = vec![0u64; 512];
    for _ in 0..2 {
        let bytes = (buf.len() * 8) as u32;
        let mut needed = 0u32;
        // SAFETY: the buffer is writable for `bytes` bytes; on success it starts with a UNICODE_STRING
        // whose characters follow it inside the same buffer.
        let status = unsafe {
            NtQueryInformationProcess(
                handle,
                ProcessCommandLineInformation,
                buf.as_mut_ptr().cast(),
                bytes,
                &mut needed,
            )
        };
        if status.is_ok() {
            // SAFETY: on success the buffer begins with a UNICODE_STRING.
            return unicode(unsafe { &*buf.as_ptr().cast::<UNICODE_STRING>() });
        }
        if needed as usize <= bytes as usize {
            break;
        }
        buf.resize((needed as usize).div_ceil(8), 0);
    }
    String::new()
}
