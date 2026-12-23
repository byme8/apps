use gpui::{Div, ElementId, SharedString, Stateful, div, prelude::*, px};

use crate::focus::{self, Kind};
use crate::glyph;
use crate::snapshot;
use crate::theme::{self, palette, radius, space, text};
use crate::widgets::{labelled, tip};

pub const CHIP_HEIGHT: f32 = 24.0;
pub const CHIP_PAD_RIGHT: f32 = 6.0;
pub const CHIP_GAP: f32 = 4.0;

pub fn filter_chip(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    tooltip: impl Into<SharedString>,
) -> Stateful<Div> {
    let p = palette();
    let label = label.into();
    let name = format!("Remove filter {label}");
    let mark = div()
        .flex_none()
        .font_family(theme::icon_family())
        .text_size(px(text::SMALL))
        .text_color(p.text_dim)
        .child(SharedString::from(glyph::X.to_string()));
    let chip = div()
        .id(id)
        .flex()
        .flex_initial()
        .items_center()
        .gap(px(CHIP_GAP))
        .h(px(CHIP_HEIGHT))
        .pl(px(space::ITEM_X))
        .pr(px(CHIP_PAD_RIGHT))
        .rounded(px(radius::BUTTON))
        .bg(p.raised)
        .text_size(px(text::BODY))
        .text_color(p.text_strong)
        .whitespace_nowrap();
    let chip = focus::control(chip, Kind::Button, true, radius::BUTTON, 0.0)
        .cursor_pointer()
        .hover(move |s| s.bg(p.control_active).text_color(p.text_strong))
        .active(move |s| s.bg(p.raised_hover))
        .hoverable_tooltip(tip(tooltip))
        .children(snapshot::control("filter chip", &label, true))
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis_start()
                .child(label),
        )
        .child(mark);
    labelled(chip, name)
}
