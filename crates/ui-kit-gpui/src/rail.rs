use gpui::{Div, ElementId, Role, SharedString, Stateful, div, prelude::*, px};

use crate::theme::{self, palette, radius, text};
use crate::widgets::tip;

pub const RAIL_WIDTH: f32 = 52.0;
pub const RAIL_ITEM_WIDTH: f32 = 43.0;
pub const RAIL_ITEM_HEIGHT: f32 = 41.0;
pub const RAIL_TOP: f32 = 4.0;
pub const RAIL_ITEM_GAP: f32 = 4.0;

pub fn rail(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    let p = palette();
    div()
        .id(id)
        .role(Role::TabList)
        .aria_label(label)
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(RAIL_ITEM_GAP))
        .w(px(RAIL_WIDTH))
        .h_full()
        .pt(px(RAIL_TOP))
        .bg(p.sidebar)
        .border_r_1()
        .border_color(p.line)
}

pub fn rail_item(
    id: impl Into<ElementId>,
    glyph: char,
    label: impl Into<SharedString>,
    key: &str,
    current: bool,
) -> Stateful<Div> {
    let p = palette();
    let label = label.into();
    let mark = div()
        .font_family(theme::icon_family())
        .text_size(px(text::ICON))
        .line_height(px(text::ICON))
        .child(SharedString::from(glyph.to_string()));
    let item = div()
        .id(id)
        .role(Role::Tab)
        .aria_label(label.clone())
        .aria_selected(current)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(RAIL_ITEM_WIDTH))
        .h(px(RAIL_ITEM_HEIGHT))
        .rounded(px(radius::BUTTON))
        .cursor_pointer()
        .hoverable_tooltip(tip(format!("{label}  {key}")))
        .child(mark);
    let item = crate::focus::control(
        item,
        crate::focus::Kind::RailItem,
        true,
        radius::BUTTON,
        0.0,
    );
    if current {
        item.bg(p.select).text_color(p.text_strong)
    } else {
        item.text_color(p.text_dim)
            .hover(move |s| s.bg(p.control_hover).text_color(p.text_strong))
    }
}
