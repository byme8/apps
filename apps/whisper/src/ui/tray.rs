use gpui::{App, Entity};

use crate::model::{AppModel, UiCommand};
use crate::platform::{
    self, Permission, PermissionState, TrayAction, TrayIcon, TrayItem, TrayMenuEntry,
};
use crate::session::{Failure, SessionState};
use crate::settings::Monitoring;

pub fn status_line(model: &AppModel) -> String {
    match &model.session {
        SessionState::Paused => "Paused. Hotkeys off, microphone released".to_owned(),
        SessionState::Idle => "Ready. Hold a dictation key".to_owned(),
        SessionState::Recording { language } => format!("Recording {}...", language.display_name()),
        SessionState::Transcribing { .. } => "Transcribing...".to_owned(),
        SessionState::Delivering => "Pasting...".to_owned(),
        SessionState::NothingHeard => "Nothing heard".to_owned(),
        SessionState::Failed(failure) => failure.message(),
        SessionState::Recovery { .. } => "Text not pasted. Copy it from the panel".to_owned(),
    }
}

fn device_line(model: &AppModel) -> String {
    match &model.active_device {
        Some(device) => format!("Input: {}", device.name),
        None => "No input device".to_owned(),
    }
}

pub fn menu_entries(model: &AppModel) -> Vec<TrayMenuEntry> {
    let active = model.settings.monitoring == Monitoring::Active;
    let action = |action, label: &str, checked| TrayMenuEntry::Action {
        action,
        label: label.to_owned(),
        enabled: true,
        checked,
    };
    let mut entries = vec![
        TrayMenuEntry::Label(status_line(model)),
        TrayMenuEntry::Label(device_line(model)),
    ];
    if let Some(permission) = missing_permission(model) {
        entries.push(TrayMenuEntry::Separator);
        entries.push(TrayMenuEntry::Label(
            Failure::PermissionMissing(permission).message(),
        ));
        let label = format!("Open {} Settings...", permission_name(permission));
        entries.push(action(
            TrayAction::OpenPermissionSettings(permission),
            &label,
            false,
        ));
    }
    entries.extend([
        TrayMenuEntry::Separator,
        action(
            TrayAction::ToggleMonitoring,
            "Listen for dictation keys",
            active,
        ),
        action(TrayAction::OpenSettings, "Settings...", false),
        TrayMenuEntry::Separator,
        action(TrayAction::Quit, "Quit NoBS Whisper", false),
    ]);
    entries
}

pub fn missing_permission(model: &AppModel) -> Option<Permission> {
    Permission::ALL.into_iter().find(|permission| {
        model
            .permissions
            .iter()
            .any(|(p, state)| p == permission && *state != PermissionState::Granted)
    })
}

fn permission_name(permission: Permission) -> &'static str {
    match permission {
        Permission::Accessibility => "Accessibility",
        Permission::InputMonitoring => "Input Monitoring",
        Permission::Microphone => "Microphone",
    }
}

pub fn icon(model: &AppModel) -> TrayIcon {
    match &model.session {
        SessionState::Recording { .. } => TrayIcon::Recording,
        SessionState::Transcribing { .. } | SessionState::Delivering => TrayIcon::Busy,
        SessionState::Failed(_) | SessionState::Recovery { .. } => TrayIcon::Problem,
        _ if missing_permission(model).is_some() => TrayIcon::Problem,
        _ if model.settings.monitoring == Monitoring::Paused => TrayIcon::Paused,
        _ => TrayIcon::Idle,
    }
}

fn command(action: TrayAction) -> UiCommand {
    match action {
        TrayAction::ToggleMonitoring => UiCommand::ToggleMonitoring,
        TrayAction::OpenSettings => UiCommand::OpenSettings,
        TrayAction::OpenPermissionSettings(permission) => {
            UiCommand::OpenPermissionSettings(permission)
        }
        TrayAction::Quit => UiCommand::Quit,
    }
}

pub fn install(model: Entity<AppModel>, cx: &mut App) {
    let (sender, receiver) = flume::unbounded::<TrayAction>();
    let mut tray: Box<dyn TrayItem> = platform::tray(Box::new(move |action| {
        let _ = sender.send(action);
    }));
    let emitter = model.clone();
    cx.spawn(async move |cx| {
        while let Ok(action) = receiver.recv_async().await {
            emitter.update(cx, |_, cx| cx.emit(command(action)));
        }
    })
    .detach();
    let mut shown: Option<(TrayIcon, Vec<TrayMenuEntry>)> = None;
    let mut refresh = move |model: &AppModel| {
        let next = (icon(model), menu_entries(model));
        if shown.as_ref() == Some(&next) {
            return;
        }
        tray.set_icon(next.0, &status_line(model));
        tray.set_menu(&next.1);
        shown = Some(next);
    };
    refresh(model.read(cx));
    cx.observe(&model, move |model, cx| refresh(model.read(cx)))
        .detach();
}
