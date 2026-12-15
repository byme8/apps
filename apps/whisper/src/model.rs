use std::collections::HashMap;

use gpui::EventEmitter;

use crate::audio::InputDevice;
use crate::platform::{Permission, PermissionState};
use crate::session::SessionState;
use crate::settings::AppSettings;
use crate::transcription::{Backend, DownloadProgress};

pub struct AppModel {
    pub settings: AppSettings,
    pub session: SessionState,
    pub level: f32,
    pub devices: Vec<InputDevice>,
    pub active_device: Option<InputDevice>,
    pub installed_models: Vec<String>,
    pub downloads: HashMap<String, DownloadProgress>,
    pub backend: Option<Backend>,
    pub permissions: Vec<(Permission, PermissionState)>,
    pub notice: Option<String>,
}

impl AppModel {
    pub fn new(settings: AppSettings) -> Self {
        let session = SessionState::resting(settings.monitoring);
        AppModel {
            settings,
            session,
            level: 0.0,
            devices: Vec::new(),
            active_device: None,
            installed_models: Vec::new(),
            downloads: HashMap::new(),
            backend: None,
            permissions: Vec::new(),
            notice: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UiCommand {
    UpdateSettings(AppSettings),
    DownloadModel(String),
    CancelDownload(String),
    DeleteModel(String),
    ActivateModel(String),
    ToggleMonitoring,
    RequestPermission(Permission),
    OpenPermissionSettings(Permission),
    CopyRecovery,
    DismissRecovery,
    OpenSettings,
    Quit,
}

impl EventEmitter<UiCommand> for AppModel {}
