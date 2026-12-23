use gpui::{Div, SharedString, div, prelude::*, px};

use crate::theme::{self, palette, space};

pub const BREADCRUMB_SEPARATOR: &str = "/";
pub const BREADCRUMB_GIVE_WAY: f32 = 1000.0;

pub fn breadcrumb(trail: &[&str]) -> Div {
    let p = palette();
    let last = trail.len().saturating_sub(1);
    let mut row = div()
        .flex()
        .min_w_0()
        .items_center()
        .gap(px(space::ITEM_X))
        .overflow_hidden();
    for (i, part) in trail.iter().enumerate() {
        if i > 0 {
            row = row.child(
                div()
                    .flex_none()
                    .text_color(p.line_strong)
                    .child(BREADCRUMB_SEPARATOR),
            );
        }
        let segment = div().child(SharedString::from(part.to_string()));
        row = row.child(if i < last {
            segment
                .min_w_0()
                .truncate()
                .flex_shrink(BREADCRUMB_GIVE_WAY)
                .text_color(p.text_dim)
        } else {
            let segment = segment.font_weight(theme::MEDIUM).text_color(p.text_strong);
            if last > 0 {
                segment.flex_none()
            } else {
                segment.min_w_0().truncate()
            }
        });
    }
    row
}
