use std::sync::atomic::{AtomicI64, Ordering};

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::Input::KeyboardAndMouse::{VIRTUAL_KEY, VK_CONTROL};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, HWND_MESSAGE, WINDOW_EX_STYLE, WINDOW_STYLE,
};
use windows::core::w;

use super::clipboard::{self, Open};
use super::mask::send_keys;
use crate::platform::{ClipboardAccess, ClipboardSnapshot, Paster, PlatformError};

const KEY_V: VIRTUAL_KEY = VIRTUAL_KEY(0x56);
const NOT_WRITTEN: i64 = i64::MIN;

pub struct WinPaster {
    owner: isize,
    written_sequence: AtomicI64,
}

impl WinPaster {
    pub fn new() -> Self {
        // SAFETY: creates a message-only STATIC window on the calling (main) thread, which lives
        // for the whole process; it only serves as the clipboard owner.
        let owner = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("Whisper clipboard"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )
        };
        WinPaster {
            owner: owner.map_or(0, |hwnd| hwnd.0 as isize),
            written_sequence: AtomicI64::new(NOT_WRITTEN),
        }
    }

    fn open(&self) -> Result<Open, PlatformError> {
        Open::new(HWND(self.owner as *mut _))
    }
}

impl Default for WinPaster {
    fn default() -> Self {
        Self::new()
    }
}

impl Paster for WinPaster {
    fn access(&self) -> ClipboardAccess {
        ClipboardAccess::AlwaysAllow
    }

    fn change_count(&self) -> i64 {
        clipboard::sequence()
    }

    fn snapshot(&self) -> Option<ClipboardSnapshot> {
        let open = self.open().ok()?;
        let change_count = clipboard::sequence();
        let items = clipboard::snapshot_items(&open)?;
        Some(ClipboardSnapshot {
            items,
            change_count,
        })
    }

    fn write(&self, text: &str) -> Result<i64, PlatformError> {
        let bytes: Vec<u8> = text
            .encode_utf16()
            .chain(std::iter::once(0))
            .flat_map(u16::to_le_bytes)
            .collect();
        {
            let open = self.open()?;
            open.empty()?;
            open.write(u32::from(CF_UNICODETEXT.0), &bytes)?;
        }
        let sequence = clipboard::sequence();
        self.written_sequence.store(sequence, Ordering::SeqCst);
        Ok(sequence)
    }

    fn restore(&self, snapshot: &ClipboardSnapshot) -> bool {
        if self.written_sequence.load(Ordering::SeqCst) == NOT_WRITTEN {
            return false;
        }
        let Ok(open) = self.open() else {
            return false;
        };
        let ours = self.written_sequence.swap(NOT_WRITTEN, Ordering::SeqCst);
        if clipboard::sequence() != ours || open.empty().is_err() {
            return false;
        }
        snapshot
            .items
            .iter()
            .flat_map(|item| &item.representations)
            .filter_map(|(format, bytes)| Some((format.parse::<u32>().ok()?, bytes)))
            .fold(true, |all, (format, bytes)| {
                open.write(format, bytes).is_ok() && all
            })
    }

    fn paste(&self) -> Result<(), PlatformError> {
        let keys = [
            (VK_CONTROL, true),
            (KEY_V, true),
            (KEY_V, false),
            (VK_CONTROL, false),
        ];
        match send_keys(&keys) as usize {
            sent if sent == keys.len() => Ok(()),
            _ => Err(PlatformError("Windows blocked the paste keystroke".into())),
        }
    }
}
