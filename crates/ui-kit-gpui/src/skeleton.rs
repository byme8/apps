use std::f64::consts::TAU;

use gpui::{Div, Length, div, prelude::*, px, relative};

use crate::theme::{palette, space};

pub const PULSE: f64 = 1.6;
pub const BAR_HEIGHT: f32 = 8.0;
const DIM: f32 = 0.4;
const DETAIL_WIDTH: f32 = 40.0;
const WIDTHS: [f32; 4] = [0.62, 0.44, 0.71, 0.53];

pub fn pulse(now: f64) -> f32 {
    let wave = 0.5 + 0.5 * (now * TAU / PULSE).cos() as f32;
    DIM + (1.0 - DIM) * wave
}

pub fn bar(width: impl Into<Length>) -> Div {
    div()
        .flex_none()
        .w(width.into())
        .h(px(BAR_HEIGHT))
        .rounded(px(BAR_HEIGHT / 2.0))
        .bg(palette().line_strong)
}

pub fn row(i: usize) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(space::CONTROL_HEIGHT))
        .px(px(space::ITEM_X))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(bar(relative(WIDTHS[i % WIDTHS.len()]))),
        )
        .child(bar(px(DETAIL_WIDTH)))
}
