use gpui::{Context, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::{palette, text};

use super::view::{name, row};
use super::{Details, DetailsEvent};
use crate::ui::pressable::pressable;

pub fn settled_row(cx: &mut Context<Details>) -> impl IntoElement + use<> {
    let does = div()
        .flex_none()
        .text_size(px(text::SMALL))
        .text_color(palette().text_dim)
        .child("Bring back");
    pressable(
        row(glyph::CHECK_CIRCLE, cx).id("details-settled"),
        "Settled. Bring back",
    )
    .hover(|s| s.bg(palette().raised_hover))
    .child(name("Settled"))
    .child(does)
    .on_click(cx.listener(|_, _, _, cx| cx.emit(DetailsEvent::BringBack)))
}
