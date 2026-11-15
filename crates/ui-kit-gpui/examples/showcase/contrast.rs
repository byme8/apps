use gpui::{AnyElement, Rgba, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, radius};

use crate::page::{block, page};

pub fn hex_of(c: Rgba) -> String {
    let b = |v: f32| (v * 255.0).round() as u8;
    format!("#{:02X}{:02X}{:02X}", b(c.r), b(c.g), b(c.b))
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

fn row(fg: (&str, Rgba), bg: (&str, Rgba), min: Option<f32>) -> AnyElement {
    let p = palette();
    let r = ratio(fg.1, bg.1);
    let (verdict, color) = match min {
        None => ("decorative", p.text_dim),
        Some(_) if r >= 7.0 => ("AAA", p.success),
        Some(min) if r >= min => ("AA", p.success),
        Some(_) => ("below", p.danger),
    };
    div()
        .flex()
        .items_center()
        .gap(px(14.0))
        .h(px(30.0))
        .child(
            div()
                .flex_none()
                .w(px(120.0))
                .h(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::BUTTON))
                .bg(bg.1)
                .border_1()
                .border_color(fg.1)
                .text_color(fg.1)
                .child("Sample 4.2 GB"),
        )
        .child(div().w(px(300.0)).child(format!("{} on {}", fg.0, bg.0)))
        .child(div().w(px(60.0)).text_color(p.text_strong).child(format!("{r:.2}")))
        .child(div().text_color(color).child(verdict))
        .into_any_element()
}

pub fn contrast() -> AnyElement {
    let p = palette();
    let text = Some(4.5);
    let graphic = Some(3.0);
    let pairs = [
        (("text", p.text), ("canvas", p.canvas), text),
        (("text", p.text), ("select", p.select), text),
        (("text_dim", p.text_dim), ("panel", p.panel), text),
        (("text_dim", p.text_dim), ("raised", p.raised), text),
        (("canvas", p.canvas), ("accent", p.accent), text),
        (("canvas", p.canvas), ("danger", p.danger), text),
        (("danger", p.danger), ("panel", p.panel), text),
        (("success", p.success), ("panel", p.panel), text),
        (("text_strong", p.text_strong), ("select", p.select), graphic),
        (("line_strong", p.line_strong), ("canvas", p.canvas), graphic),
        (("line_strong", p.line_strong), ("panel", p.panel), graphic),
        (("line_strong", p.line_strong), ("raised", p.raised), graphic),
        (("icon_dim", p.icon_dim), ("canvas", p.canvas), graphic),
        (("line", p.line), ("canvas", p.canvas), None),
        (("line", p.line), ("panel", p.panel), None),
        (("line", p.line), ("raised", p.raised), None),
    ];
    let mut table = div().flex().flex_col();
    for (fg, bg, min) in pairs {
        table = table.child(row(fg, bg, min));
    }
    page("Contrast", "WCAG 2 ratios computed from the installed palette at run time.")
        .child(block(
            "Pairs",
            Some("text needs 4.5:1, edges and graphics 3:1; line is decorative only"),
            table,
        ))
        .into_any_element()
}
