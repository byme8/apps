use std::ffi::OsString;

use gpui::{AnyView, App, AppContext, Context, Entity, IntoElement, Render, Window};

use crate::audio::InputDevice;
use crate::language::Language;
use crate::model::AppModel;
use crate::platform::{Permission, PermissionState};
use crate::session::SessionState;
use crate::settings::AppSettings;
use crate::transcription::Backend;
use crate::ui::hud;
use crate::ui::settings_window::SettingsWindow;

const WINDOW_ARGUMENT: &str = "--window";
const STAGE: (f32, f32) = (480.0, 300.0);
const SETTINGS_STAGE: (f32, f32) = (1300.0, 800.0);
const LEVEL: f32 = 0.08;
const RECOVERED: &str =
    "The quarterly report is ready for review; the figures for March still need a second look.";

pub fn window_name(args: impl IntoIterator<Item = OsString>) -> String {
    let args: Vec<OsString> = args.into_iter().collect();
    args.iter()
        .position(|a| a == WINDOW_ARGUMENT)
        .and_then(|at| args.get(at + 1))
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "settings".to_owned())
}

pub fn stage_size(window: &str) -> (f32, f32) {
    match window {
        "hud" | "recovery" => STAGE,
        _ => SETTINGS_STAGE,
    }
}

fn model() -> AppModel {
    let settings = AppSettings {
        model_id: Some("large-v3-turbo".to_owned()),
        ..AppSettings::default()
    };
    let mut model = AppModel::new(settings);
    let device = |id: &str, name: &str| InputDevice {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    model.devices = vec![
        device("builtin", "MacBook Pro Microphone"),
        device("usb", "USB Audio Interface"),
    ];
    model.active_device = model.devices.first().cloned();
    model.installed_models = vec!["large-v3-turbo".to_owned()];
    model.backend = Some(Backend::Metal);
    model.permissions = vec![
        (Permission::Accessibility, PermissionState::Granted),
        (Permission::InputMonitoring, PermissionState::Denied),
        (Permission::Microphone, PermissionState::NotDetermined),
    ];
    model
}

fn session(window: &str) -> Option<SessionState> {
    match window {
        "hud" => Some(SessionState::Recording {
            language: Language::English,
        }),
        "recovery" => Some(SessionState::Recovery {
            text: RECOVERED.to_owned(),
            reason: "No text field had focus.".to_owned(),
        }),
        _ => None,
    }
}

pub struct Stage(AnyView);

impl Render for Stage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

pub fn stage(
    args: impl IntoIterator<Item = OsString>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Stage> {
    let mut state = model();
    state.level = LEVEL;
    let session = session(&window_name(args));
    if let Some(session) = &session {
        state.session = session.clone();
    }
    let model = cx.new(|_| state);
    let view: AnyView = match session {
        None => cx.new(|cx| SettingsWindow::new(model, window, cx)).into(),
        Some(session) => {
            let content = hud::content_size(&session, cx).unwrap_or(STAGE);
            cx.new(|cx| hud::Hud::new(model, window, cx).framed(content))
                .into()
        }
    };
    cx.new(|_| Stage(view))
}
