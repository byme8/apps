use gpui::{Div, ElementId, SharedString, Stateful, div, prelude::*, px};

use crate::focus::{self, Kind};
use crate::theme::{self, palette, radius, space, text};
use crate::{glyph, snapshot};

pub const SELECT_GAP: f32 = 6.0;

pub fn select_button(
    id: impl Into<ElementId>,
    value: impl Into<SharedString>,
    detail: Option<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let p = palette();
    let value = value.into();
    let caret = div()
        .flex_none()
        .font_family(theme::icon_family())
        .text_size(px(text::BODY))
        .line_height(px(text::BODY))
        .text_color(p.text_dim)
        .child(SharedString::from(glyph::CARET_DOWN.to_string()));
    let base = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(SELECT_GAP))
        .h(px(space::CONTROL_HEIGHT))
        .px(px(space::ITEM_X))
        .rounded(px(radius::BUTTON))
        .border_1()
        .border_color(p.control_line)
        .bg(p.control)
        .text_size(px(text::BODY))
        .text_color(p.text)
        .whitespace_nowrap()
        .children(snapshot::control("select", &value, enabled))
        .child(div().flex_shrink(1.0).min_w_0().truncate().child(value))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(p.text_dim)
                .children(detail),
        )
        .child(caret);
    let base = focus::control(base, Kind::Button, enabled, radius::BUTTON, 1.0);
    if !enabled {
        return base.opacity(theme::DISABLED_ALPHA);
    }
    base.cursor_pointer()
        .hover(move |s| s.bg(p.control_hover).text_color(p.text_strong))
        .active(move |s| s.bg(p.control_active).text_color(p.text_strong))
}
