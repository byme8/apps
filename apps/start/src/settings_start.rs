use gpui::{ClickEvent, Context, Div, div, prelude::*, px};
use ui_kit_gpui::dialog::checkbox;
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::button;

use crate::autostart;
use crate::settings::Settings;
use crate::settings_view::{card, section};

const ROW_HEIGHT: f32 = 42.0;
const CELL_PAD: f32 = 12.0;

impl Settings {
    pub fn start_section(&self, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let sign_in_label = if cfg!(target_os = "macos") {
            "Run Start when you log in to macOS"
        } else {
            "Run Start when you sign in to Windows"
        };
        let at_sign_in = checkbox("settings-autostart", sign_in_label, self.autostart).on_click(
            cx.listener(|s: &mut Settings, _: &ClickEvent, _, cx| {
                let result = autostart::set(!s.autostart);
                s.autostart = autostart::enabled();
                s.note = result
                    .err()
                    .map(|e| format!("Startup not changed: {e}").into());
                cx.notify();
            }),
        );
        let quit = button("settings-quit", "Quit Start", true)
            .on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.quit()));
        let quit_row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(CELL_PAD))
            .px(px(CELL_PAD))
            .h(px(ROW_HEIGHT))
            .border_t_1()
            .border_color(p.line)
            .child(
                div()
                    .text_color(p.text_dim)
                    .child("Start keeps running in the background so the hotkey works."),
            )
            .child(quit);
        section("Start", None).child(
            card()
                .child(div().px(px(CELL_PAD)).py(px(10.0)).child(at_sign_in))
                .child(quit_row),
        )
    }
}
