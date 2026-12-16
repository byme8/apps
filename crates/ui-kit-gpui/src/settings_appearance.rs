use std::io;

use gpui::{Context, Div, div, prelude::*, px};

use crate::appearance_store;
use crate::dialog::{SelectRadio, on_select, radio, radio_group};
use crate::settings_page::{CELL_PAD, ROW_HEIGHT};
use crate::theme::{self, Appearance};

pub const CHOICES: [(Appearance, &str); 3] = [
    (Appearance::System, "System"),
    (Appearance::Light, "Light"),
    (Appearance::Dark, "Dark"),
];
pub const CHOICE_GAP: f32 = 16.0;
pub const LABEL: &str = "Theme for every app";

pub fn appearance_row<V: 'static>(
    cx: &mut Context<V>,
    on_result: fn(&mut V, io::Result<()>, &mut Context<V>),
) -> Div {
    let chosen = theme::appearance();
    let mut choices = radio_group("settings-appearance", "Theme")
        .flex()
        .gap(px(CHOICE_GAP));
    for (appearance, name) in CHOICES {
        let choice = radio(format!("appearance-{name}"), name, chosen == appearance);
        choices = choices.child(on_select(
            choice,
            cx.listener(move |view: &mut V, _: &SelectRadio, _, cx| {
                let result = appearance_store::choose(appearance, cx);
                on_result(view, result, cx);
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
        .child(div().min_w_0().truncate().child(LABEL))
        .child(choices)
}
