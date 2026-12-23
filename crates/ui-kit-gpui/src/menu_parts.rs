use gpui::{Div, Rgba, SharedString, div, prelude::*, px};

use crate::theme::{self, palette, text};

pub fn edge() -> Rgba {
    theme::tint(palette().line_strong, theme::fills().menu_edge)
}

pub(crate) fn shortcut(keys: SharedString) -> Div {
    div()
        .flex_none()
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .font_weight(theme::MEDIUM)
        .text_color(palette().text_dim)
        .child(keys)
}
