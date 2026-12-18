use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, w};

use super::registry::read_string;
use crate::platform::{Permission, PermissionState, Permissions};

const MICROPHONE_CONSENT: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\microphone";
const MICROPHONE_SETTINGS: &str = "ms-settings:privacy-microphone";

fn microphone_state() -> PermissionState {
    let desktop_apps = format!("{MICROPHONE_CONSENT}\\NonPackaged");
    let switches = [
        (HKEY_LOCAL_MACHINE, MICROPHONE_CONSENT),
        (HKEY_CURRENT_USER, MICROPHONE_CONSENT),
        (HKEY_CURRENT_USER, desktop_apps.as_str()),
    ];
    let denied = switches
        .into_iter()
        .any(|(root, key)| read_string(root, key, "Value").as_deref() == Some("Deny"));
    if denied {
        PermissionState::Denied
    } else {
        PermissionState::Granted
    }
}

#[derive(Default)]
pub struct WinPermissions {}

impl WinPermissions {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Permissions for WinPermissions {
    fn state(&self, permission: Permission) -> PermissionState {
        match permission {
            Permission::Microphone => microphone_state(),
            Permission::Accessibility | Permission::InputMonitoring => PermissionState::Granted,
        }
    }

    fn request(&self, _permission: Permission) {}

    fn open_settings(&self, permission: Permission) {
        if permission != Permission::Microphone {
            return;
        }
        // SAFETY: every string argument is NUL-terminated and outlives the call.
        unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                &HSTRING::from(MICROPHONE_SETTINGS),
                None,
                None,
                SW_SHOWNORMAL,
            )
        };
    }
}
