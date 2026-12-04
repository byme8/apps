use gpui::{App, BorderStyle, Hsla, TextAlign, TextRun, Window, font, point, px, quad, rgba};

use super::rect::Rect;
use super::{
    CHIP_FILL, CHIP_FILL_ALPHA, CHIP_FONT, CHIP_LINE, CHIP_PAD_X, CHIP_PAD_Y, CHIP_TEXT,
    DEPTH_COLORS,
};
use crate::theme;

pub(super) fn color(rgb: u32, alpha: f32) -> Hsla {
    let mut color: Hsla = rgba((rgb << 8) | 0xFF).into();
    color.a = alpha;
    color
}

pub(super) fn depth_color(depth: usize) -> u32 {
    DEPTH_COLORS[depth % DEPTH_COLORS.len()]
}

pub(super) fn stroke(window: &mut Window, rect: Rect, width: f32, color: Hsla, radius: f32) {
    window.paint_quad(quad(
        rect.bounds(),
        px(radius),
        gpui::transparent_black(),
        px(width),
        color,
        BorderStyle::Solid,
    ));
}

pub(super) fn fill(window: &mut Window, rect: Rect, color: Hsla) {
    window.paint_quad(gpui::fill(rect.bounds(), color));
}

#[derive(Clone, Copy)]
pub(super) enum Align {
    Start,
    Center,
    End,
}

impl Align {
    fn offset(self, extent: f32) -> f32 {
        match self {
            Self::Start => 0.0,
            Self::Center => extent / 2.0,
            Self::End => extent,
        }
    }
}

pub(super) fn chip(
    window: &mut Window,
    cx: &mut App,
    at: (f32, f32),
    anchor: (Align, Align),
    text: String,
    bounds: Rect,
) -> Rect {
    let run = TextRun {
        len: text.len(),
        font: font(theme::fonts(cx).body.clone()),
        color: color(CHIP_TEXT, 1.0),
        ..Default::default()
    };
    let line = window
        .text_system()
        .shape_line(text.into(), px(CHIP_FONT), &[run], None);
    let width = f32::from(line.width) + CHIP_PAD_X * 2.0;
    let height = CHIP_LINE + CHIP_PAD_Y * 2.0;
    let l = at.0 - anchor.0.offset(width);
    let t = at.1 - anchor.1.offset(height);
    let mut rect = Rect {
        l,
        t,
        r: l + width,
        b: t + height,
    };
    rect = rect.translate(
        (bounds.l - rect.l).max(0.0) - (rect.r - bounds.r).max(0.0),
        (bounds.t - rect.t).max(0.0) - (rect.b - bounds.b).max(0.0),
    );
    window.paint_quad(quad(
        rect.bounds(),
        px(3.0),
        color(CHIP_FILL, CHIP_FILL_ALPHA),
        px(0.0),
        gpui::transparent_black(),
        BorderStyle::Solid,
    ));
    let _ = line.paint(
        point(px(rect.l + CHIP_PAD_X), px(rect.t + CHIP_PAD_Y)),
        px(CHIP_LINE),
        TextAlign::Left,
        None,
        window,
        cx,
    );
    rect
}
