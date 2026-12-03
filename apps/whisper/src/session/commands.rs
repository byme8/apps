use std::time::Duration;

use gpui::{ClipboardItem, Context, Task};

use crate::audio::input_devices;
use crate::input::hold::HoldInput;
use crate::model::UiCommand;
use crate::platform::{self, Permission, PermissionState};
use crate::session::coordinator::{Coordinator, blocking};
use crate::session::state::{Failure, SessionEvent, SessionState};
use crate::settings::AppSettings;
use crate::ui::settings_window;
use crate::ui::tray::missing_permission;

const REFRESH_INTERVAL: Duration = Duration::from_secs(5);

impl Coordinator {
    pub(super) fn on_command(&mut self, command: UiCommand, cx: &mut Context<Self>) {
        match command {
            UiCommand::UpdateSettings(settings) => self.update_settings(settings, cx),
            UiCommand::DownloadModel(id) => self.download(id, cx),
            UiCommand::CancelDownload(id) => {
                if let Some(token) = self.downloads.get(&id) {
                    token.cancel();
                }
            }
            UiCommand::DeleteModel(id) => self.delete_model(id, cx),
            UiCommand::ActivateModel(id) => self.activate(id, cx),
            UiCommand::ToggleMonitoring => self.toggle_monitoring(cx),
            UiCommand::RequestPermission(permission) => {
                self.platform.permissions.request(permission);
                self.refresh_permissions(cx);
            }
            UiCommand::OpenPermissionSettings(permission) => {
                self.platform.permissions.open_settings(permission)
            }
            UiCommand::CopyRecovery => {
                if let SessionState::Recovery { text, .. } = self.session.state() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                    self.dispatch(SessionEvent::RecoveryDismissed, cx);
                }
            }
            UiCommand::DismissRecovery => self.dispatch(SessionEvent::RecoveryDismissed, cx),
            UiCommand::OpenSettings => self.open_settings(cx),
            UiCommand::Quit => cx.quit(),
        }
    }

    pub fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.refresh_permissions(cx);
        self.refresh_installed(cx);
        settings_window::open(self.model.clone(), cx);
    }

    pub(super) fn apply_start_at_login(&mut self, on: bool, cx: &mut Context<Self>) {
        if let Err(error) = platform::sync_start_at_login(on) {
            self.set_notice(
                Some(format!("Start at sign-in could not be set: {error}")),
                cx,
            );
        }
    }

    fn update_settings(&mut self, next: AppSettings, cx: &mut Context<Self>) {
        let previous = self.settings(cx);
        if next == previous {
            return;
        }
        let stored = next.clone();
        self.change_settings(cx, move |settings| *settings = stored);
        if next.assignments() != previous.assignments() {
            self.feed(HoldInput::AssignmentsChanged(next.assignments()), cx);
        }
        if next.monitoring != previous.monitoring {
            self.apply_monitoring(next.monitoring, cx);
        }
        if next.start_at_login != previous.start_at_login {
            self.apply_start_at_login(next.start_at_login, cx);
        }
        if next.devices != previous.devices {
            let present = self.model.read(cx).devices.clone();
            self.set_devices(present, cx);
        }
        if next.model_id != previous.model_id {
            match next.model_id {
                Some(id) => self.activate(id, cx),
                None => self.unload(cx),
            }
        }
    }

    pub(super) fn refresh_permissions(&mut self, cx: &mut Context<Self>) {
        let states: Vec<_> = Permission::ALL
            .into_iter()
            .map(|p| (p, self.permission(p)))
            .collect();
        let input_monitoring = |list: &[(Permission, PermissionState)]| {
            list.iter()
                .any(|(p, s)| *p == Permission::InputMonitoring && *s == PermissionState::Granted)
        };
        let previous = self.model.read(cx).permissions.clone();
        let newly_granted = input_monitoring(&states) && !input_monitoring(&previous);
        let missing_before = missing_permission(self.model.read(cx));
        if previous != states {
            self.model.update(cx, |model, cx| {
                model.permissions = states;
                cx.notify();
            });
        }
        let missing = missing_permission(self.model.read(cx));
        if missing != missing_before || previous.is_empty() {
            self.show_missing_permission(missing, missing_before.is_none(), cx);
        }
        self.update_readiness(cx);
        if newly_granted && !previous.is_empty() {
            self.start_keys(cx);
        }
    }

    fn show_missing_permission(
        &mut self,
        missing: Option<Permission>,
        newly: bool,
        cx: &mut Context<Self>,
    ) {
        match missing {
            Some(permission) => {
                let message = format!(
                    "{} Allow NoBS Whisper in System Settings, Privacy & Security; dictation is off until then.",
                    Failure::PermissionMissing(permission).message()
                );
                eprintln!("whisper: {message}");
                self.permission_notice = Some(message.clone());
                self.set_notice(Some(message), cx);
                if newly {
                    settings_window::open_at_permissions(self.model.clone(), cx);
                }
            }
            None => {
                if self.permission_notice.take().is_some() {
                    eprintln!("whisper: all permissions granted");
                    self.set_notice(self.key_error.clone(), cx);
                }
            }
        }
    }

    pub(super) fn start_keys(&mut self, cx: &mut Context<Self>) {
        if self.platform.keys.is_running() {
            return;
        }
        let (sender, receiver) = flume::unbounded();
        let started = self.platform.keys.start(Box::new(move |event| {
            let _ = sender.send(event);
        }));
        match started {
            Ok(()) => {
                eprintln!("whisper: key observer started");
                if self.key_error.take().is_some() {
                    self.set_notice(self.permission_notice.clone(), cx);
                }
                let modifiers = self.platform.keys.current_modifiers();
                self.feed(HoldInput::ObservationResumed { modifiers }, cx);
                self.key_pump = Some(cx.spawn(async move |this, cx| {
                    while let Ok(event) = receiver.recv_async().await {
                        if this
                            .update(cx, |this, cx| this.feed(HoldInput::Key(event), cx))
                            .is_err()
                        {
                            break;
                        }
                    }
                }));
            }
            Err(error) => {
                let message = format!(
                    "Hotkeys are off: {error}. Grant Input Monitoring, then reopen Whisper."
                );
                eprintln!("whisper: {message}");
                self.key_error = Some(message.clone());
                self.set_notice(Some(message), cx);
            }
        }
    }

    pub(super) fn spawn_refresh(&mut self, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                let devices = blocking(input_devices).await.unwrap_or_default();
                let alive = this.update(cx, |this, cx| {
                    this.set_devices(devices, cx);
                    this.refresh_permissions(cx);
                });
                if alive.is_err() {
                    break;
                }
                cx.background_executor().timer(REFRESH_INTERVAL).await;
            }
        })
    }
}
