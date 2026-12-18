#[cfg(target_os = "macos")]
pub mod mac;
#[cfg(target_os = "windows")]
pub mod win;

use std::fmt;

use crate::input::{KeyEvent, Modifiers};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlatformError(pub String);

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

pub type KeySink = Box<dyn Fn(KeyEvent) + Send + Sync + 'static>;

pub trait KeyObserver {
    fn start(&mut self, sink: KeySink) -> Result<(), PlatformError>;
    fn stop(&mut self);
    fn is_running(&self) -> bool;
    fn current_modifiers(&self) -> Modifiers;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipboardItem {
    pub representations: Vec<(String, Vec<u8>)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipboardSnapshot {
    pub items: Vec<ClipboardItem>,
    pub change_count: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipboardAccess {
    AlwaysAllow,
    Restricted,
}

pub trait Paster {
    fn access(&self) -> ClipboardAccess;
    fn change_count(&self) -> i64;
    fn snapshot(&self) -> Option<ClipboardSnapshot>;
    fn write(&self, text: &str) -> Result<i64, PlatformError>;
    fn restore(&self, snapshot: &ClipboardSnapshot) -> bool;
    fn paste(&self) -> Result<(), PlatformError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FocusedElement {
    Unknown,
    None,
    Element {
        app: Option<String>,
        role: Option<String>,
        editable: bool,
    },
}

pub trait FocusProbe {
    fn focused_element(&self) -> FocusedElement;
    fn secure_input_enabled(&self) -> bool;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Permission {
    Accessibility,
    InputMonitoring,
    Microphone,
}

impl Permission {
    pub const ALL: [Permission; 3] = [
        Permission::Accessibility,
        Permission::InputMonitoring,
        Permission::Microphone,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionState {
    Granted,
    Denied,
    NotDetermined,
}

pub trait Permissions {
    fn state(&self, permission: Permission) -> PermissionState;
    fn request(&self, permission: Permission);
    fn open_settings(&self, permission: Permission);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayIcon {
    Idle,
    Paused,
    Recording,
    Busy,
    Problem,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrayAction {
    ToggleMonitoring,
    OpenSettings,
    OpenPermissionSettings(Permission),
    Quit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrayMenuEntry {
    Action {
        action: TrayAction,
        label: String,
        enabled: bool,
        checked: bool,
    },
    Label(String),
    Separator,
}

pub type TraySink = Box<dyn Fn(TrayAction) + 'static>;

pub trait TrayItem {
    fn set_icon(&mut self, icon: TrayIcon, tooltip: &str);
    fn set_menu(&mut self, entries: &[TrayMenuEntry]);
}

pub struct Platform {
    pub keys: Box<dyn KeyObserver>,
    pub paster: Box<dyn Paster>,
    pub focus: Box<dyn FocusProbe>,
    pub permissions: Box<dyn Permissions>,
}

#[cfg(target_os = "macos")]
pub fn platform() -> Platform {
    Platform {
        keys: Box::new(mac::keys::MacKeyObserver::new()),
        paster: Box::new(mac::paste::MacPaster::new()),
        focus: Box::new(mac::focus::MacFocusProbe::new()),
        permissions: Box::new(mac::permissions::MacPermissions::new()),
    }
}

#[cfg(target_os = "macos")]
pub fn tray(on_action: TraySink) -> Box<dyn TrayItem> {
    Box::new(mac::tray::MacTray::new(on_action))
}

#[cfg(target_os = "macos")]
pub fn sync_start_at_login(on: bool) -> Result<(), PlatformError> {
    mac::autostart::sync(on).map_err(PlatformError)
}

#[cfg(target_os = "windows")]
pub fn platform() -> Platform {
    Platform {
        keys: Box::new(win::keys::WinKeyObserver::new()),
        paster: Box::new(win::paste::WinPaster::new()),
        focus: Box::new(win::focus::WinFocusProbe::new()),
        permissions: Box::new(win::permissions::WinPermissions::new()),
    }
}

#[cfg(target_os = "windows")]
pub fn tray(on_action: TraySink) -> Box<dyn TrayItem> {
    Box::new(win::tray::WinTray::new(on_action))
}

#[cfg(target_os = "windows")]
pub fn sync_start_at_login(on: bool) -> Result<(), PlatformError> {
    win::autostart::sync(on).map_err(PlatformError)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn sync_start_at_login(on: bool) -> Result<(), PlatformError> {
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn platform() -> Platform {
    todo!("platform layer for this OS")
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn tray(on_action: TraySink) -> Box<dyn TrayItem> {
    todo!("tray for this OS")
}
