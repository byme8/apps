use std::thread;
use std::time::Duration;

use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData,
    GetClipboardSequenceNumber, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{
    GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};

use crate::platform::{ClipboardItem, PlatformError};

const OPEN_ATTEMPTS: u32 = 20;
const OPEN_RETRY: Duration = Duration::from_millis(10);
const GDI_HANDLE_FORMATS: [u32; 8] = [2, 3, 9, 14, 0x80, 0x82, 0x83, 0x8E];
const PRIVATE_FORMATS: std::ops::RangeInclusive<u32> = 0x200..=0x2FF;
const GDI_PRIVATE_FORMATS: std::ops::RangeInclusive<u32> = 0x300..=0x3FF;

pub(super) struct Open;

impl Open {
    pub(super) fn new(owner: HWND) -> Result<Self, PlatformError> {
        for _ in 0..OPEN_ATTEMPTS {
            // SAFETY: `owner` is a window this process created; the clipboard is closed on drop.
            if unsafe { OpenClipboard(Some(owner)) }.is_ok() {
                return Ok(Open);
            }
            thread::sleep(OPEN_RETRY);
        }
        Err(PlatformError("another app is holding the clipboard".into()))
    }

    pub(super) fn empty(&self) -> Result<(), PlatformError> {
        // SAFETY: the clipboard is open by this thread.
        unsafe { EmptyClipboard() }.map_err(|error| PlatformError(error.message()))
    }

    pub(super) fn formats(&self) -> Vec<u32> {
        let mut formats = Vec::new();
        let mut format = 0;
        loop {
            // SAFETY: the clipboard is open by this thread.
            format = unsafe { EnumClipboardFormats(format) };
            if format == 0 {
                return formats;
            }
            formats.push(format);
        }
    }

    pub(super) fn read(&self, format: u32) -> Option<Vec<u8>> {
        // SAFETY: the clipboard is open by this thread; the handle stays owned by the clipboard.
        let handle = unsafe { GetClipboardData(format) }.ok()?;
        let memory = HGLOBAL(handle.0);
        // SAFETY: `memory` is a global memory object; it is unlocked before returning.
        unsafe {
            let size = GlobalSize(memory);
            let data = GlobalLock(memory) as *const u8;
            if data.is_null() {
                return None;
            }
            let bytes = std::slice::from_raw_parts(data, size).to_vec();
            let _ = GlobalUnlock(memory);
            Some(bytes)
        }
    }

    pub(super) fn write(&self, format: u32, bytes: &[u8]) -> Result<(), PlatformError> {
        let fail = |error: windows::core::Error| PlatformError(error.message());
        // SAFETY: allocates and fills a movable block that the clipboard takes ownership of on
        // success; on failure the block is freed here.
        unsafe {
            let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)).map_err(fail)?;
            let data = GlobalLock(memory) as *mut u8;
            if data.is_null() {
                let _ = GlobalFree(Some(memory));
                return Err(PlatformError("could not lock clipboard memory".into()));
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), data, bytes.len());
            let _ = GlobalUnlock(memory);
            if let Err(error) = SetClipboardData(format, Some(HANDLE(memory.0))) {
                let _ = GlobalFree(Some(memory));
                return Err(fail(error));
            }
        }
        Ok(())
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: the clipboard was opened by this thread in `Open::new`.
        let _ = unsafe { CloseClipboard() };
    }
}

pub(super) fn sequence() -> i64 {
    // SAFETY: GetClipboardSequenceNumber has no preconditions.
    i64::from(unsafe { GetClipboardSequenceNumber() })
}

pub(super) fn restorable(format: u32) -> bool {
    !GDI_HANDLE_FORMATS.contains(&format)
        && !PRIVATE_FORMATS.contains(&format)
        && !GDI_PRIVATE_FORMATS.contains(&format)
}

pub(super) fn snapshot_items(open: &Open) -> Option<Vec<ClipboardItem>> {
    let representations: Vec<(String, Vec<u8>)> = open
        .formats()
        .into_iter()
        .filter(|f| restorable(*f))
        .filter_map(|format| Some((format.to_string(), open.read(format)?)))
        .collect();
    Some(if representations.is_empty() {
        Vec::new()
    } else {
        vec![ClipboardItem { representations }]
    })
}
