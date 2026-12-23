use gpui::{Div, Rgba, div, prelude::*, px, relative};

use crate::theme::{palette, radius, space, stroke};

pub const METER_MIN_FILL: f32 = 2.0;

pub fn meter(frac: f32, color: Rgba) -> Div {
    let frac = frac.clamp(0.0, 1.0);
    let track = div()
        .relative()
        .w_full()
        .h(px(space::METER_HEIGHT))
        .rounded(px(radius::METER))
        .bg(palette().raised);
    if frac <= 0.0 {
        return track;
    }
    track.child(
        div()
            .absolute()
            .left_0()
            .top_0()
            .h_full()
            .w(relative(frac))
            .min_w(px(METER_MIN_FILL))
            .rounded(px(radius::METER))
            .bg(color),
    )
}

pub const RULE_HEIGHT: f32 = 4.0;
pub const RULE_GAP: f32 = 2.0;
const RULE_STEPS: u8 = 10;

pub fn ruled_meter(frac: f32, color: Rgba) -> Div {
    let p = palette();
    let mut rule = div().relative().w_full().h(px(RULE_HEIGHT));
    for i in 0..=RULE_STEPS {
        let at = f32::from(i) / f32::from(RULE_STEPS);
        let tick = div()
            .absolute()
            .top_0()
            .h_full()
            .w(px(stroke::HAIRLINE))
            .bg(p.icon_dim);
        rule = rule.child(if i == RULE_STEPS {
            tick.right_0()
        } else {
            tick.left(relative(at))
        });
    }
    div()
        .flex()
        .flex_col()
        .gap(px(RULE_GAP))
        .child(meter(frac, color))
        .child(rule)
}
