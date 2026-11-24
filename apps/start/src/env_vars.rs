use std::ffi::c_void;

use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_SUCCESS, LPARAM, WPARAM,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, REG_EXPAND_SZ, REG_SZ, RegCloseKey,
    RegDeleteKeyValueW, RegEnumValueW, RegOpenKeyExW, RegSetKeyValueW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

const USER_KEY: PCWSTR = w!("Environment");
const SYSTEM_KEY: PCWSTR = w!(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment");
const BROADCAST_TIMEOUT_MS: u32 = 5000;
const NAME_UNITS: usize = 16384;
const FIRST_DATA_BYTES: usize = 8192;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Var {
    pub name: String,
    pub value: String,
}

pub fn user() -> Result<Vec<Var>, String> {
    list(HKEY_CURRENT_USER, USER_KEY)
}

pub fn system() -> Vec<Var> {
    list(HKEY_LOCAL_MACHINE, SYSTEM_KEY).unwrap_or_default()
}

pub fn set_user(name: &str, value: &str) -> Result<(), String> {
    let expand = value.contains('%') || name.eq_ignore_ascii_case("Path");
    let kind = if expand { REG_EXPAND_SZ } else { REG_SZ };
    let name = HSTRING::from(name);
    let data = HSTRING::from(value);
    let bytes = (data.len() + 1) * size_of::<u16>();
    // SAFETY: `name` and `data` are NUL-terminated UTF-16 strings that outlive the call, and
    // `bytes` covers `data` including its terminator.
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            USER_KEY,
            &name,
            kind.0,
            Some(data.as_ptr().cast::<c_void>()),
            bytes as u32,
        )
    };
    status.ok().map_err(|e| e.message())
}

pub fn delete_user(name: &str) -> Result<(), String> {
    let name = HSTRING::from(name);
    // SAFETY: the key and value names are NUL-terminated strings that outlive the call.
    let status = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, USER_KEY, &name) };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    status.ok().map_err(|e| e.message())
}

pub fn announce() {
    std::thread::spawn(|| {
        let area = w!("Environment");
        // SAFETY: `area` is a static NUL-terminated string; the call only reads it.
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                WPARAM(0),
                LPARAM(area.as_ptr() as isize),
                SMTO_ABORTIFHUNG,
                BROADCAST_TIMEOUT_MS,
                None,
            );
        }
    });
}

fn list(root: HKEY, path: PCWSTR) -> Result<Vec<Var>, String> {
    let mut key = HKEY::default();
    // SAFETY: `path` is a static NUL-terminated string and `key` receives the opened handle.
    let status = unsafe { RegOpenKeyExW(root, path, None, KEY_READ, &mut key) };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(Vec::new());
    }
    status.ok().map_err(|e| e.message())?;
    let mut vars = Vec::new();
    let mut name = vec![0u16; NAME_UNITS];
    let mut data = vec![0u8; FIRST_DATA_BYTES];
    let mut index = 0u32;
    loop {
        let mut name_len = name.len() as u32;
        let mut data_len = data.len() as u32;
        let mut kind = 0u32;
        // SAFETY: `name` holds `name_len` UTF-16 units and `data` holds `data_len` bytes; both
        // lengths are updated by the call, and `key` is open.
        let status = unsafe {
            RegEnumValueW(
                key,
                index,
                Some(PWSTR(name.as_mut_ptr())),
                &mut name_len,
                None,
                Some(&mut kind),
                Some(data.as_mut_ptr()),
                Some(&mut data_len),
            )
        };
        if status == ERROR_MORE_DATA {
            data.resize(data_len as usize + 2, 0);
            continue;
        }
        if status != ERROR_SUCCESS {
            break;
        }
        index += 1;
        if kind != REG_SZ.0 && kind != REG_EXPAND_SZ.0 {
            continue;
        }
        let units: Vec<u16> = data[..data_len as usize]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| u16::from_le_bytes(*p))
            .take_while(|u| *u != 0)
            .collect();
        vars.push(Var {
            name: String::from_utf16_lossy(&name[..name_len as usize]),
            value: String::from_utf16_lossy(&units),
        });
    }
    // SAFETY: `key` was opened above and is closed exactly once.
    let _ = unsafe { RegCloseKey(key) };
    vars.sort_by_key(|v| v.name.to_lowercase());
    Ok(vars)
}
