use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows::Win32::System::Registry::{
    HKEY, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::{HSTRING, PCWSTR};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub(super) fn read_string(root: HKEY, key: &str, name: &str) -> Option<String> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let mut buffer = [0u16; 512];
    let mut size = (buffer.len() * 2) as u32;
    // SAFETY: `buffer` and `size` describe a valid output buffer for the call.
    let status = unsafe {
        RegGetValueW(
            root,
            &key,
            &name,
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if status.is_err() {
        return None;
    }
    let length = (size as usize / 2).saturating_sub(1);
    Some(String::from_utf16_lossy(&buffer[..length]))
}

pub(super) fn write_string(root: HKEY, key: &str, name: &str, value: &str) -> Result<(), String> {
    let (key, name, value) = (HSTRING::from(key), HSTRING::from(name), wide(value));
    // SAFETY: `value` is a NUL-terminated UTF-16 buffer whose byte length is passed alongside.
    let status = unsafe {
        RegSetKeyValueW(
            root,
            &key,
            &name,
            REG_SZ.0,
            Some(value.as_ptr().cast()),
            (value.len() * 2) as u32,
        )
    };
    status.ok().map_err(|error| error.message())
}

pub(super) fn delete_value(root: HKEY, key: &str, name: &str) -> Result<(), String> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    // SAFETY: both arguments are NUL-terminated strings that outlive the call.
    let status = unsafe { RegDeleteKeyValueW(root, &key, PCWSTR(name.as_ptr())) };
    if status.is_ok() || status == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(status.to_hresult().message())
    }
}
