use gpui::{Div, ElementId, Role, SharedString, Stateful, div, prelude::*, px};

use crate::columns::HEADER_HEIGHT;
use crate::table::{
    ARROW_GAP, CELL_PAD_X, LABEL_LINE, NAME_MIN_WIDTH, TOTAL_LINE, TOTALS_HEADER_HEIGHT,
};
use crate::theme::{self, layout, palette, space, text};
use crate::widgets::UNIT_GAP;

pub struct HeaderCell {
    pub label: SharedString,
    pub arrow: Option<&'static str>,
    pub total: Option<SharedString>,
    pub width: Option<f32>,
    pub unit_slot: Option<f32>,
    pub accessible: SharedString,
}

pub fn header_row() -> Div {
    header_row_sized(HEADER_HEIGHT)
}

pub fn header_row_with_totals() -> Div {
    header_row_sized(TOTALS_HEADER_HEIGHT)
}

fn header_row_sized(height: f32) -> Div {
    let p = palette();
    div()
        .flex()
        .flex_none()
        .w_full()
        .h(px(height))
        .px(px(space::ROW_INSET_X))
        .bg(p.panel)
        .border_b_1()
        .border_color(p.line)
}

pub fn header_cell(id: impl Into<ElementId>, c: HeaderCell) -> Stateful<Div> {
    let p = palette();
    let mut label = div()
        .flex()
        .whitespace_nowrap()
        .line_height(px(LABEL_LINE))
        .text_size(px(text::SMALL))
        .font_weight(theme::MEDIUM)
        .text_color(p.text_dim)
        .child(c.label);
    if let Some(arrow) = c.arrow {
        label = label.child(
            div()
                .pl(px(ARROW_GAP))
                .font_weight(theme::REGULAR)
                .text_color(p.text_dim)
                .child(arrow),
        );
    }
    let small = || {
        div()
            .whitespace_nowrap()
            .line_height(px(TOTAL_LINE))
            .text_size(px(text::SMALL))
            .text_color(p.text_dim)
    };
    let cell = div()
        .id(id)
        .role(Role::Button)
        .aria_label(c.accessible)
        .flex()
        .flex_col()
        .justify_center()
        .h_full()
        .px(px(CELL_PAD_X))
        .overflow_hidden()
        .cursor_pointer()
        .hover(move |s| s.bg(p.control_hover))
        .active(move |s| s.bg(p.select));
    match c.width {
        None => cell
            .flex_1()
            .min_w(px(NAME_MIN_WIDTH))
            .items_start()
            .child(label)
            .children(c.total.map(|total| small().child(total))),
        Some(width) => {
            let slot = c.unit_slot.unwrap_or(layout::UNIT_SLOT);
            let total = c.total.map(|total| {
                let (number, unit) = theme::split_size(&total);
                div().flex().child(small().child(number.to_owned())).child(
                    small()
                        .w(px(slot))
                        .when(slot > 0.0, |d| d.pl(px(UNIT_GAP)))
                        .child(unit.to_owned()),
                )
            });
            cell.flex_none()
                .w(px(width))
                .items_end()
                .child(label)
                .children(total)
        }
    }
}
