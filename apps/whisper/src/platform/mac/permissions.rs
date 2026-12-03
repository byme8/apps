use block2::RcBlock;
use objc2::runtime::Bool;
use objc2_app_kit::NSWorkspace;
use objc2_application_services::{
    AXIsProcessTrusted, AXIsProcessTrustedWithOptions, kAXTrustedCheckOptionPrompt,
};
use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaTypeAudio};
use objc2_core_foundation::{CFBoolean, CFDictionary, CFString};
use objc2_core_graphics::{CGPreflightListenEventAccess, CGRequestListenEventAccess};
use objc2_foundation::{NSString, NSURL};

use crate::platform::{Permission, PermissionState, Permissions};

const PRIVACY_PANE: &str = "x-apple.systempreferences:com.apple.preference.security";
const HID_REQUEST_LISTEN_EVENT: u32 = 1;
const HID_ACCESS_UNKNOWN: u32 = 2;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOHIDCheckAccess(request_type: u32) -> u32;
}

fn anchor(permission: Permission) -> &'static str {
    match permission {
        Permission::Accessibility => "Privacy_Accessibility",
        Permission::InputMonitoring => "Privacy_ListenEvent",
        Permission::Microphone => "Privacy_Microphone",
    }
}

fn accessibility_trusted(prompt: bool) -> bool {
    if !prompt {
        // SAFETY: AXIsProcessTrusted takes no arguments and only reads the TCC state.
        return unsafe { AXIsProcessTrusted() };
    }
    // SAFETY: reading an immutable ApplicationServices constant.
    let key: &CFString = unsafe { kAXTrustedCheckOptionPrompt };
    let options = CFDictionary::from_slices(&[key], &[CFBoolean::new(true)]);
    // SAFETY: the options dictionary maps the documented CFString key to a CFBoolean, as the API expects.
    unsafe { AXIsProcessTrustedWithOptions(Some(options.as_opaque())) }
}

fn input_monitoring_state() -> PermissionState {
    if CGPreflightListenEventAccess() {
        return PermissionState::Granted;
    }
    // SAFETY: IOHIDCheckAccess only reads the TCC state for the given request type.
    match unsafe { IOHIDCheckAccess(HID_REQUEST_LISTEN_EVENT) } {
        HID_ACCESS_UNKNOWN => PermissionState::NotDetermined,
        _ => PermissionState::Denied,
    }
}

fn microphone_state() -> PermissionState {
    // SAFETY: reading an immutable AVFoundation constant.
    let Some(audio) = (unsafe { AVMediaTypeAudio }) else {
        return PermissionState::Denied;
    };
    // SAFETY: AVMediaTypeAudio is one of the two media types the method accepts.
    match unsafe { AVCaptureDevice::authorizationStatusForMediaType(audio) } {
        AVAuthorizationStatus::Authorized => PermissionState::Granted,
        AVAuthorizationStatus::NotDetermined => PermissionState::NotDetermined,
        _ => PermissionState::Denied,
    }
}

fn request_microphone() {
    // SAFETY: reading an immutable AVFoundation constant.
    let Some(audio) = (unsafe { AVMediaTypeAudio }) else {
        return;
    };
    let handler = RcBlock::new(|_granted: Bool| {});
    // SAFETY: AVMediaTypeAudio is an accepted media type and the block is retained by AVFoundation
    // for as long as it needs it.
    unsafe { AVCaptureDevice::requestAccessForMediaType_completionHandler(audio, &handler) };
}

pub struct MacPermissions {}

impl MacPermissions {
    pub fn new() -> Self {
        MacPermissions {}
    }
}

impl Default for MacPermissions {
    fn default() -> Self {
        Self::new()
    }
}

impl Permissions for MacPermissions {
    fn state(&self, permission: Permission) -> PermissionState {
        match permission {
            Permission::Accessibility if accessibility_trusted(false) => PermissionState::Granted,
            Permission::Accessibility => PermissionState::Denied,
            Permission::InputMonitoring => input_monitoring_state(),
            Permission::Microphone => microphone_state(),
        }
    }

    fn request(&self, permission: Permission) {
        match permission {
            Permission::Accessibility => {
                accessibility_trusted(true);
            }
            Permission::InputMonitoring => {
                CGRequestListenEventAccess();
            }
            Permission::Microphone => request_microphone(),
        }
    }

    fn open_settings(&self, permission: Permission) {
        let link = NSString::from_str(&format!("{PRIVACY_PANE}?{}", anchor(permission)));
        if let Some(url) = NSURL::URLWithString(&link) {
            NSWorkspace::sharedWorkspace().openURL(&url);
        }
    }
}
