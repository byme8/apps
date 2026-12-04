use gpui::{ClickEvent, Context, Div, div, prelude::*, px};
use ui_kit_gpui::dialog::checkbox;
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::{STRONG, palette};
use ui_kit_gpui::widgets::{button, icon_button, tip};

use crate::audio::{DeviceEntry, InputDevice};
use crate::model::UiCommand;
use crate::platform::{Permission, PermissionState};
use crate::settings::Monitoring;
use crate::ui::settings_window::{SettingsWindow, card, dim, row, section, small_dim};

const STATE_WIDTH: f32 = 110.0;

fn permission_text(permission: Permission) -> (&'static str, &'static str) {
    match permission {
        Permission::Microphone => ("Microphone", "Records while a dictation key is held."),
        Permission::InputMonitoring => {
            ("Input Monitoring", "Sees the dictation keys in every app.")
        }
        Permission::Accessibility => ("Accessibility", "Pastes the text into the focused app."),
    }
}

fn listed_devices(entries: &[DeviceEntry], present: &[InputDevice]) -> Vec<DeviceEntry> {
    let mut listed = entries.to_vec();
    for device in present {
        if !listed.iter().any(|entry| entry.id == device.id) {
            listed.push(DeviceEntry {
                id: device.id.clone(),
                name: device.name.clone(),
                blocked: false,
            });
        }
    }
    listed
}

impl SettingsWindow {
    pub fn devices_section(&mut self, cx: &mut Context<Self>) -> Div {
        let model = self.model.read(cx);
        let present = model.devices.clone();
        let active = model.active_device.as_ref().map(|device| device.id.clone());
        let listed = listed_devices(&model.settings.devices.entries, &present);
        let mut list = card();
        if listed.is_empty() {
            list = list.child(
                row(true)
                    .py(px(12.0))
                    .child(dim("No microphones yet. Connect one and it shows up here.")),
            );
        }
        let last = listed.len().saturating_sub(1);
        for (index, entry) in listed.into_iter().enumerate() {
            let connected = present.iter().any(|device| device.id == entry.id);
            let in_use = active.as_deref() == Some(entry.id.as_str());
            list = list.child(self.device_row(index, last, entry, connected, in_use, &present, cx));
        }
        let hint = small_dim("The first connected microphone that is not blocked is used.");
        section("Microphones", Some(hint)).child(list)
    }

    #[allow(clippy::too_many_arguments)]
    fn device_row(
        &self,
        index: usize,
        last: usize,
        entry: DeviceEntry,
        connected: bool,
        in_use: bool,
        present: &[InputDevice],
        cx: &mut Context<Self>,
    ) -> Div {
        let p = palette();
        let mover = |target: usize, present: Vec<InputDevice>, id: String| {
            cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| {
                let (present, id) = (present.clone(), id.clone());
                this.change_settings(cx, move |settings| {
                    settings.devices.record_seen(&present);
                    settings.devices.move_to(&id, target);
                });
            })
        };
        let up = icon_button(("device-up", index), glyph::CARET_UP, None, index > 0)
            .hoverable_tooltip(tip("Prefer this microphone"))
            .on_click(mover(
                index.saturating_sub(1),
                present.to_vec(),
                entry.id.clone(),
            ));
        let down = icon_button(
            ("device-down", index),
            glyph::CARET_DOWN,
            None,
            index < last,
        )
        .hoverable_tooltip(tip("Prefer it less"))
        .on_click(mover(index + 1, present.to_vec(), entry.id.clone()));
        let (id, name, blocked) = (entry.id.clone(), entry.name.clone(), entry.blocked);
        let block = checkbox(format!("device-blocked-{index}"), "Blocked", blocked).on_click(
            cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| {
                let (id, name) = (id.clone(), name.clone());
                this.change_settings(cx, move |settings| {
                    settings.devices.set_blocked(&id, &name, !blocked)
                });
            }),
        );
        let state = if in_use {
            div().text_color(p.success).child("In use")
        } else if !connected {
            dim("Not connected")
        } else {
            div()
        };
        let name = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .when(in_use, |d| d.font_weight(STRONG).text_color(p.text_strong))
            .when(!connected, |d| d.text_color(p.text_dim))
            .child(entry.name);
        row(index == 0)
            .child(name)
            .child(state.w(px(STATE_WIDTH)).flex_none())
            .child(block)
            .child(div().flex().flex_none().child(up).child(down))
    }

    pub fn listening_section(&mut self, cx: &mut Context<Self>) -> Div {
        let active = self.model.read(cx).settings.monitoring == Monitoring::Active;
        let toggle =
            checkbox("monitoring", "Listen for dictation keys", active).on_click(cx.listener(
                |this: &mut Self, _: &ClickEvent, _, cx| this.emit(UiCommand::ToggleMonitoring, cx),
            ));
        let hint = if active {
            "Hold a dictation key in any app to dictate into it."
        } else {
            "Paused: the keys do nothing and the microphone is released."
        };
        let at_sign_in = self.model.read(cx).settings.start_at_login;
        let sign_in = checkbox(
            "settings-autostart",
            "Open NoBS Whisper when you sign in",
            at_sign_in,
        )
        .on_click(cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| {
            this.change_settings(cx, move |settings| settings.start_at_login = !at_sign_in)
        }));
        section("Listening", None).child(
            card()
                .child(
                    row(true)
                        .child(toggle)
                        .child(div().flex_1())
                        .child(small_dim(hint)),
                )
                .child(row(false).child(sign_in)),
        )
    }

    pub fn permissions_section(&mut self, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let permissions = self.model.read(cx).permissions.clone();
        let mut list = card();
        for (index, permission) in Permission::ALL.into_iter().enumerate() {
            let state = permissions
                .iter()
                .find(|(p, _)| *p == permission)
                .map(|(_, state)| *state);
            let (name, purpose) = permission_text(permission);
            let (label, colour) = match state {
                Some(PermissionState::Granted) => ("Allowed", p.success),
                Some(PermissionState::Denied) => ("Not allowed", p.danger_text),
                Some(PermissionState::NotDetermined) | None => ("Not asked yet", p.text_dim),
            };
            let action = match state {
                Some(PermissionState::Granted) => None,
                Some(PermissionState::NotDetermined) => Some(
                    button(("permission-request", index), "Ask", true).on_click(cx.listener(
                        move |this: &mut Self, _: &ClickEvent, _, cx| {
                            this.emit(UiCommand::RequestPermission(permission), cx)
                        },
                    )),
                ),
                _ => Some(
                    button(("permission-open", index), "Open System Settings", true).on_click(
                        cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| {
                            this.emit(UiCommand::OpenPermissionSettings(permission), cx)
                        }),
                    ),
                ),
            };
            let text = div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .py(px(8.0))
                .child(div().text_color(p.text_strong).child(name))
                .child(small_dim(purpose));
            list = list.child(
                row(index == 0)
                    .child(text)
                    .child(
                        div()
                            .w(px(STATE_WIDTH))
                            .flex_none()
                            .text_color(colour)
                            .child(label),
                    )
                    .children(action),
            );
        }
        section("Permissions", None).child(list)
    }
}
