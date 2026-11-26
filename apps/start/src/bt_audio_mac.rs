use std::ffi::{CStr, CString, c_char};

use objc2::rc::autoreleasepool;
use objc2::runtime::{AnyObject, Bool};
use objc2::{class, msg_send};

use crate::item::AudioDevice;
use crate::launch::Outcome;

const MAJOR_CLASS_AUDIO: u32 = 0x04;
const IO_RETURN_SUCCESS: i32 = 0;

#[link(name = "IOBluetooth", kind = "framework")]
unsafe extern "C" {}

pub fn list() -> flume::Receiver<Vec<AudioDevice>> {
    let (tx, rx) = flume::bounded(1);
    std::thread::Builder::new()
        .name("bt-audio-list".into())
        .spawn(move || tx.send(scan()).ok())
        .ok();
    rx
}

pub fn toggle(device: &AudioDevice) -> flume::Receiver<Outcome> {
    let device = device.clone();
    let (tx, rx) = flume::bounded(1);
    let failed = tx.clone();
    let spawned = std::thread::Builder::new()
        .name("bt-audio-toggle".into())
        .spawn(move || tx.send(switch(&device)).ok());
    if let Err(e) = spawned {
        failed.send(Outcome::Failed(e.to_string())).ok();
    }
    rx
}

fn text(string: *mut AnyObject) -> Option<String> {
    if string.is_null() {
        return None;
    }
    // SAFETY: `string` is a live NSString; its UTF8String buffer lives as long as the enclosing
    // autorelease pool, and it is copied before the pool drains.
    unsafe {
        let raw: *const c_char = msg_send![string, UTF8String];
        (!raw.is_null()).then(|| CStr::from_ptr(raw).to_string_lossy().into_owned())
    }
}

fn scan() -> Vec<AudioDevice> {
    autoreleasepool(|_| {
        // SAFETY: IOBluetoothDevice's class and instance methods are called with their documented
        // signatures; every object comes from `pairedDevices` and is used inside this pool.
        unsafe {
            let paired: *mut AnyObject = msg_send![class!(IOBluetoothDevice), pairedDevices];
            if paired.is_null() {
                return Vec::new();
            }
            let count: usize = msg_send![paired, count];
            let mut list: Vec<AudioDevice> = (0..count)
                .filter_map(|i| {
                    let device: *mut AnyObject = msg_send![paired, objectAtIndex: i];
                    let major: u32 = msg_send![device, deviceClassMajor];
                    if major != MAJOR_CLASS_AUDIO {
                        return None;
                    }
                    let name = text(msg_send![device, nameOrAddress])?;
                    let address = text(msg_send![device, addressString])?;
                    let connected: Bool = msg_send![device, isConnected];
                    Some(AudioDevice {
                        name,
                        connected: connected.as_bool(),
                        ids: vec![address],
                    })
                })
                .collect();
            list.sort_by(|a, b| a.name.cmp(&b.name));
            list
        }
    })
}

fn switch(device: &AudioDevice) -> Outcome {
    let Some(address) = device
        .ids
        .first()
        .and_then(|a| CString::new(a.as_str()).ok())
    else {
        return Outcome::Failed("the device has no Bluetooth address".into());
    };
    autoreleasepool(|_| {
        // SAFETY: `address` is a NUL-terminated string that outlives the calls; the device object
        // is checked for nil before use and stays inside this pool.
        unsafe {
            let string: *mut AnyObject =
                msg_send![class!(NSString), stringWithUTF8String: address.as_ptr()];
            let found: *mut AnyObject =
                msg_send![class!(IOBluetoothDevice), deviceWithAddressString: string];
            if found.is_null() {
                return Outcome::Failed("the device is no longer paired".into());
            }
            let connected: Bool = msg_send![found, isConnected];
            let status: i32 = if connected.as_bool() {
                msg_send![found, closeConnection]
            } else {
                msg_send![found, openConnection]
            };
            if status == IO_RETURN_SUCCESS {
                Outcome::Opened
            } else {
                Outcome::Failed(format!("IOBluetooth error {status:#x}"))
            }
        }
    })
}
