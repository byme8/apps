use gpui::{AnyElement, Rgba, div, prelude::*, px};
use ui_kit_gpui::theme::{self, Palette, SeriesColors, palette, radius};
use ui_kit_gpui::widgets::pressed_fill;

use crate::app_theme::{LIGHT_PALETTE, PALETTE};
use crate::page::{block, caption, page};

const SAMPLE_WIDTH: f32 = 120.0;
const NAME_WIDTH: f32 = 300.0;
const RESULT_WIDTH: f32 = 130.0;
const GAP: f32 = 14.0;

pub fn hex_of(c: Rgba) -> String {
    let b = |v: f32| (v * 255.0).round() as u8;
    let solid = format!("#{:02X}{:02X}{:02X}", b(c.r), b(c.g), b(c.b));
    if c.a < 1.0 {
        format!("{solid} at {:.2}", c.a)
    } else {
        solid
    }
}

fn over(canvas: Rgba, fill: Rgba) -> Rgba {
    theme::lerp(canvas, Rgba { a: 1.0, ..fill }, fill.a)
}

fn luminance(c: Rgba) -> f32 {
    let lin = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

fn ratio(a: Rgba, b: Rgba) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

type Pick = Box<dyn Fn(&Palette, &SeriesColors) -> (Rgba, Rgba)>;

struct Pair {
    name: String,
    min: Option<f32>,
    pick: Pick,
}

fn pair(
    name: impl Into<String>,
    min: Option<f32>,
    pick: impl Fn(&Palette, &SeriesColors) -> (Rgba, Rgba) + 'static,
) -> Pair {
    Pair {
        name: name.into(),
        min,
        pick: Box::new(pick),
    }
}

fn verdict(r: f32, min: Option<f32>) -> AnyElement {
    let p = palette();
    let (word, color) = match min {
        None => ("decorative", p.text_dim),
        Some(_) if r >= 7.0 => ("AAA", p.success),
        Some(min) if r >= min => ("AA", p.success),
        Some(_) => ("below", p.danger),
    };
    div()
        .flex()
        .flex_none()
        .w(px(RESULT_WIDTH))
        .gap(px(10.0))
        .child(
            div()
                .w(px(44.0))
                .text_color(p.text_strong)
                .child(format!("{r:.2}")),
        )
        .child(div().text_color(color).child(word))
        .into_any_element()
}

fn row(pair: &Pair) -> AnyElement {
    let (fg, bg) = (pair.pick)(palette(), theme::series());
    let dark = (pair.pick)(&PALETTE, &SeriesColors::DARK);
    let light = (pair.pick)(&LIGHT_PALETTE, &SeriesColors::LIGHT);
    div()
        .flex()
        .items_center()
        .gap(px(GAP))
        .h(px(30.0))
        .child(
            div()
                .flex_none()
                .w(px(SAMPLE_WIDTH))
                .h(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::BUTTON))
                .bg(bg)
                .border_1()
                .border_color(fg)
                .text_color(fg)
                .child("Sample 4.2 GB"),
        )
        .child(div().flex_none().w(px(NAME_WIDTH)).child(pair.name.clone()))
        .child(verdict(ratio(dark.0, dark.1), pair.min))
        .child(verdict(ratio(light.0, light.1), pair.min))
        .into_any_element()
}

fn pairs() -> Vec<Pair> {
    let text = Some(4.5);
    let graphic = Some(3.0);
    let mut pairs = vec![
        pair("text on canvas", text, |p, _| (p.text, p.canvas)),
        pair("text on select", text, |p, _| {
            (p.text, over(p.canvas, p.select))
        }),
        pair("text_dim on panel", text, |p, _| (p.text_dim, p.panel)),
        pair("text_dim on raised", text, |p, _| (p.text_dim, p.raised)),
        pair("text_dim on popover", text, |p, _| (p.text_dim, p.popover)),
        pair("text_dim on control_hover", text, |p, _| {
            (p.text_dim, p.control_hover)
        }),
        pair("text on control_active", text, |p, _| {
            (p.text, p.control_active)
        }),
        pair("modified on popover", text, |p, _| (p.modified, p.popover)),
        pair("asking on popover", text, |p, _| (p.asking, p.popover)),
        pair("on_fill on primary", text, |p, _| (p.on_fill, p.primary)),
        pair("on_fill on pressed primary", text, |p, _| {
            (p.on_fill, pressed_fill(p.primary, p.on_fill))
        }),
        pair("on_fill on danger", text, |p, _| (p.on_fill, p.danger)),
        pair("on_fill on pressed danger", text, |p, _| {
            (p.on_fill, pressed_fill(p.danger, p.on_fill))
        }),
        pair("danger on panel", graphic, |p, _| (p.danger, p.panel)),
        pair("danger_text on canvas", text, |p, _| {
            (p.danger_text, p.canvas)
        }),
        pair("success on panel", text, |p, _| (p.success, p.panel)),
        pair("text_strong on select", graphic, |p, _| {
            (p.text_strong, over(p.canvas, p.select))
        }),
        pair("line_strong on canvas", graphic, |p, _| {
            (p.line_strong, p.canvas)
        }),
        pair("line_strong on panel", graphic, |p, _| {
            (p.line_strong, p.panel)
        }),
        pair("line_strong on raised", graphic, |p, _| {
            (p.line_strong, p.raised)
        }),
        pair("line_strong on popover", graphic, |p, _| {
            (p.line_strong, p.popover)
        }),
        pair("accent on canvas", graphic, |p, _| (p.accent, p.canvas)),
        pair("icon on canvas", graphic, |p, _| (p.icon, p.canvas)),
        pair("icon_dim on canvas", graphic, |p, _| (p.icon_dim, p.canvas)),
    ];
    for i in 0..SeriesColors::DARK.colors.len() {
        pairs.push(pair(
            format!("series {i} on canvas"),
            graphic,
            move |p, s| (s.color(i), p.canvas),
        ));
    }
    pairs.push(pair("series other on canvas", graphic, |p, s| {
        (s.other, p.canvas)
    }));
    pairs.push(pair("line on canvas", None, |p, _| (p.line, p.canvas)));
    pairs.push(pair("line on panel", None, |p, _| (p.line, p.panel)));
    pairs.push(pair("line on raised", None, |p, _| (p.line, p.raised)));
    pairs.push(pair("control_line on canvas", None, |p, _| {
        (p.control_line, p.canvas)
    }));
    pairs
}

pub fn contrast() -> AnyElement {
    let head = |s: &'static str| caption(s).flex_none().w(px(RESULT_WIDTH));
    let mut table = div().flex().flex_col().child(
        div()
            .flex()
            .gap(px(GAP))
            .child(
                caption("sample in the active mode")
                    .flex_none()
                    .w(px(SAMPLE_WIDTH + GAP + NAME_WIDTH)),
            )
            .child(head("Dark"))
            .child(head("Light")),
    );
    for pair in &pairs() {
        table = table.child(row(pair));
    }
    page(
        "Contrast",
        "WCAG 2 ratios computed from both installed palettes at run time.",
    )
    .child(block(
        "Pairs",
        Some("text needs 4.5:1, marks and graphics 3:1; line and control_line are decorative only"),
        table,
    ))
    .into_any_element()
}
