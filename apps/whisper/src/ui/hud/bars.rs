use gpui::{Div, ParentElement, Styled, div, px};
use ui_kit_gpui::theme::{palette, tint};

pub const BARS: usize = 14;
pub const BAR_WIDTH: f32 = 3.0;
pub const BAR_GAP: f32 = 2.0;
const BAR_MIN: f32 = 6.0;
const BAR_RISE: f32 = 10.0;
const LEVEL_GAIN: f32 = 4.0;

pub fn width() -> f32 {
    BARS as f32 * BAR_WIDTH + (BARS - 1) as f32 * BAR_GAP
}

pub fn level_bars(level: f32) -> Div {
    let p = palette();
    let lit = (level * LEVEL_GAIN).sqrt().min(1.0);
    let middle = (BARS - 1) as f32 / 2.0;
    let mut bars = div().flex().flex_none().items_center().gap(px(BAR_GAP));
    for index in 0..BARS {
        let threshold = index as f32 / BARS as f32;
        let distance = (index as f32 - middle).abs() / middle;
        let colour = if lit > threshold {
            p.accent
        } else {
            tint(p.text_dim, 0.22)
        };
        bars = bars.child(
            div()
                .w(px(BAR_WIDTH))
                .h(px(BAR_MIN + (1.0 - distance) * BAR_RISE))
                .rounded(px(1.0))
                .bg(colour),
        );
    }
    bars
}
