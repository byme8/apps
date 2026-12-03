use std::sync::atomic::{AtomicI64, Ordering};

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::sel;
use objc2_app_kit::{
    NSPasteboard, NSPasteboardAccessBehavior, NSPasteboardItem, NSPasteboardTypeString,
    NSPasteboardWriting,
};
use objc2_core_graphics::{
    CGEvent, CGEventFlags, CGEventSource, CGEventSourceStateID, CGEventTapLocation,
};
use objc2_foundation::{NSArray, NSData, NSObjectProtocol, NSString};

use crate::platform::{ClipboardAccess, ClipboardItem, ClipboardSnapshot, Paster, PlatformError};

const PASTE_KEY_V: u16 = 9;
const PROMISED_TYPE_PREFIX: &str = "com.apple.pasteboard.promised";
const NOT_WRITTEN: i64 = i64::MIN;

pub struct MacPaster {
    written_change_count: AtomicI64,
}

impl MacPaster {
    pub fn new() -> Self {
        MacPaster {
            written_change_count: AtomicI64::new(NOT_WRITTEN),
        }
    }

    fn pasteboard() -> Retained<NSPasteboard> {
        NSPasteboard::generalPasteboard()
    }

    fn snapshot_item(item: &NSPasteboardItem) -> Option<ClipboardItem> {
        let mut representations = Vec::new();
        for kind in item.types().iter() {
            let name = kind.to_string();
            if name.starts_with(PROMISED_TYPE_PREFIX) {
                return None;
            }
            representations.push((name, item.dataForType(&kind)?.to_vec()));
        }
        Some(ClipboardItem { representations })
    }

    fn restored_item(
        item: &ClipboardItem,
    ) -> Option<Retained<ProtocolObject<dyn NSPasteboardWriting>>> {
        if item.representations.is_empty() {
            return None;
        }
        let restored = NSPasteboardItem::new();
        for (kind, bytes) in &item.representations {
            restored.setData_forType(&NSData::with_bytes(bytes), &NSString::from_str(kind));
        }
        Some(ProtocolObject::from_retained(restored))
    }

    fn post_key(source: &CGEventSource, key_down: bool) -> Result<(), PlatformError> {
        let event = CGEvent::new_keyboard_event(Some(source), PASTE_KEY_V, key_down)
            .ok_or_else(|| PlatformError("could not create the paste keystroke".into()))?;
        CGEvent::set_flags(Some(&event), CGEventFlags::MaskCommand);
        CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
        Ok(())
    }
}

impl Default for MacPaster {
    fn default() -> Self {
        Self::new()
    }
}

impl Paster for MacPaster {
    fn access(&self) -> ClipboardAccess {
        let pasteboard = Self::pasteboard();
        if !pasteboard.respondsToSelector(sel!(accessBehavior)) {
            return ClipboardAccess::AlwaysAllow;
        }
        match pasteboard.accessBehavior() {
            NSPasteboardAccessBehavior::AlwaysAllow => ClipboardAccess::AlwaysAllow,
            _ => ClipboardAccess::Restricted,
        }
    }

    fn change_count(&self) -> i64 {
        Self::pasteboard().changeCount() as i64
    }

    fn snapshot(&self) -> Option<ClipboardSnapshot> {
        if self.access() != ClipboardAccess::AlwaysAllow {
            return None;
        }
        let pasteboard = Self::pasteboard();
        let change_count = pasteboard.changeCount() as i64;
        let items = match pasteboard.pasteboardItems() {
            Some(items) => items
                .iter()
                .map(|item| Self::snapshot_item(&item))
                .collect::<Option<Vec<_>>>()?,
            None => Vec::new(),
        };
        Some(ClipboardSnapshot {
            items,
            change_count,
        })
    }

    fn write(&self, text: &str) -> Result<i64, PlatformError> {
        let pasteboard = Self::pasteboard();
        pasteboard.clearContents();
        // SAFETY: reading an immutable AppKit constant.
        let string_type = unsafe { NSPasteboardTypeString };
        if !pasteboard.setString_forType(&NSString::from_str(text), string_type) {
            return Err(PlatformError("the clipboard refused the text".into()));
        }
        let count = pasteboard.changeCount() as i64;
        self.written_change_count.store(count, Ordering::SeqCst);
        Ok(count)
    }

    fn restore(&self, snapshot: &ClipboardSnapshot) -> bool {
        let pasteboard = Self::pasteboard();
        let ours = self
            .written_change_count
            .swap(NOT_WRITTEN, Ordering::SeqCst);
        if ours == NOT_WRITTEN || pasteboard.changeCount() as i64 != ours {
            return false;
        }
        let items: Vec<_> = snapshot
            .items
            .iter()
            .filter_map(Self::restored_item)
            .collect();
        pasteboard.clearContents();
        if items.is_empty() {
            return true;
        }
        pasteboard.writeObjects(&NSArray::from_retained_slice(&items))
    }

    fn paste(&self) -> Result<(), PlatformError> {
        let source = CGEventSource::new(CGEventSourceStateID::CombinedSessionState)
            .ok_or_else(|| PlatformError("could not create an event source".into()))?;
        Self::post_key(&source, true)?;
        Self::post_key(&source, false)
    }
}
