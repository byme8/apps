use std::ffi::c_void;
use std::path::Path;

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW,
    RegSetKeyValueW,
};
use windows::core::{HSTRING, PCWSTR, w};

const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const TASK_MANAGER_SWITCH_KEY: PCWSTR =
    w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");
const VALUE: PCWSTR = w!("NoBS Start");
const BUFFER_BYTES: usize = 2048;

pub fn command_line(exe: &Path) -> String {
    format!("\"{}\"", exe.display())
}

pub fn runs(registered: &str, exe: &Path) -> bool {
    let registered = registered.trim().trim_matches('"');
    registered.eq_ignore_ascii_case(&exe.display().to_string())
}

pub fn turned_off(task_manager_switch: &[u8]) -> bool {
    task_manager_switch
        .first()
        .is_some_and(|flag| flag % 2 == 1)
}

pub fn enabled() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let registered = read(RUN_KEY, true).map(|bytes| {
        let wide: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .take_while(|unit| *unit != 0)
            .collect();
        String::from_utf16_lossy(&wide)
    });
    registered.is_some_and(|line| runs(&line, &exe))
        && !read(TASK_MANAGER_SWITCH_KEY, false).is_some_and(|flags| turned_off(&flags))
}

pub fn set(on: bool) -> Result<(), String> {
    if !on {
        return delete(RUN_KEY);
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let line = HSTRING::from(command_line(&exe));
    let bytes = (line.len() + 1) * size_of::<u16>();
    // SAFETY: `line` is a NUL-terminated UTF-16 string of `bytes` bytes that outlives the call.
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            VALUE,
            REG_SZ.0,
            Some(line.as_ptr().cast::<c_void>()),
            bytes as u32,
        )
    };
    check(status)?;
    delete(TASK_MANAGER_SWITCH_KEY)
}

fn read(key: PCWSTR, text: bool) -> Option<Vec<u8>> {
    let mut buffer = vec![0u8; BUFFER_BYTES];
    let mut len = buffer.len() as u32;
    let kind = if text {
        RRF_RT_REG_SZ
    } else {
        RRF_RT_REG_BINARY
    };
    // SAFETY: `buffer` is writable for `len` bytes, and `len` receives the number of bytes written.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            VALUE,
            kind,
            None,
            Some(buffer.as_mut_ptr().cast::<c_void>()),
            Some(&mut len),
        )
    };
    (status == ERROR_SUCCESS).then(|| {
        buffer.truncate(len as usize);
        buffer
    })
}

fn delete(key: PCWSTR) -> Result<(), String> {
    // SAFETY: the key and value names are static NUL-terminated strings.
    let status = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key, VALUE) };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    check(status)
}

fn check(status: WIN32_ERROR) -> Result<(), String> {
    status.ok().map_err(|e| e.message())
}

#[cfg(test)]
#[path = "autostart_tests.rs"]
mod tests;
