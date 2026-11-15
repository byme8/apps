use std::io;

use gpui::{App, ClickEvent, Context, Div, div, prelude::*, px};
use ui_kit_gpui::appearance_store;
use ui_kit_gpui::dialog::{SelectRadio, checkbox, on_select, radio, radio_group};
use ui_kit_gpui::theme::{self, Appearance, palette};

use crate::command_dialog::edit_store;
use crate::settings::Settings;
use crate::settings_view::{card, section};

const CHOICES: [(Appearance, &str); 3] = [
    (Appearance::System, "System"),
    (Appearance::Light, "Light"),
    (Appearance::Dark, "Dark"),
];
const CHOICE_GAP: f32 = 16.0;
const ROW_HEIGHT: f32 = 42.0;
const CELL_PAD: f32 = 12.0;

impl Settings {
    pub fn appearance_section(&self, cx: &mut Context<Self>) -> Div {
        let on = self.store.read(cx).show_app_icons;
        let toggle = checkbox("settings-app-icons", "Show Windows app icons", on).on_click(
            cx.listener(|s: &mut Settings, _: &ClickEvent, _, cx| {
                let result = edit_store(&s.store, cx, |st| {
                    st.show_app_icons = !st.show_app_icons;
                    st.save()
                });
                crate::icons::reset(cx);
                s.note = result.err().map(|e| format!("Not saved: {e}").into());
                cx.notify();
            }),
        );
        section("Appearance", None).child(
            card().child(self.mode_row(cx)).child(
                div()
                    .px(px(CELL_PAD))
                    .py(px(10.0))
                    .border_t_1()
                    .border_color(palette().line)
                    .child(toggle),
            ),
        )
    }

    fn mode_row(&self, cx: &mut Context<Self>) -> Div {
        let chosen = theme::appearance();
        let mut choices = radio_group("settings-appearance", "Theme")
            .flex()
            .gap(px(CHOICE_GAP));
        for (appearance, name) in CHOICES {
            let choice = radio(format!("appearance-{name}"), name, chosen == appearance);
            choices = choices.child(on_select(
                choice,
                cx.listener(move |s: &mut Settings, _: &SelectRadio, _, cx| {
                    let result = choose(appearance, cx);
                    s.note = result.err().map(|e| format!("Theme not saved: {e}").into());
                    cx.notify();
                }),
            ));
        }
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(CELL_PAD))
            .px(px(CELL_PAD))
            .h(px(ROW_HEIGHT))
            .child(div().min_w_0().truncate().child("Theme for every NoBS app"))
            .child(choices)
    }
}

fn choose(appearance: Appearance, cx: &mut App) -> io::Result<()> {
    let saved = match appearance_store::default_path() {
        Some(path) if appearance_store::capture_override().is_none() => {
            appearance_store::save(&path, appearance)
        }
        _ => Ok(()),
    };
    appearance_store::apply(appearance, cx);
    saved
}
