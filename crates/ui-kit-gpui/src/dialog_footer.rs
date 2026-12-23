use gpui::{Div, div, prelude::*, px};

use crate::theme::{self, ModeKind, palette, radius, space, stroke};

const ABOVE: f32 = 24.0;
const PAD_Y: f32 = 16.0;
const FILL_DARK: f32 = 0.022;

pub fn actions() -> Div {
    let p = palette();
    div()
        .flex_none()
        .mt(px(ABOVE))
        .mx(px(-space::DIALOG_PAD))
        .mb(px(-space::DIALOG_PAD))
        .px(px(space::DIALOG_PAD))
        .py(px(PAD_Y))
        .flex()
        .justify_end()
        .gap(px(space::ITEM_X))
        .rounded_b(px(radius::DIALOG - stroke::HAIRLINE))
        .border_t_1()
        .border_color(crate::menu::edge())
        .bg(match theme::mode() {
            ModeKind::Dark => theme::tint(p.text_strong, FILL_DARK),
            ModeKind::Light => p.panel,
        })
}
