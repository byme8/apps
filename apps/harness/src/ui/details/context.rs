use gpui::{Div, div, prelude::*, px, transparent_black};
use ui_kit_gpui::theme::{palette, text};
use ui_kit_gpui::widgets::{meter, tip};

use super::view::{ROW_GAP, ROW_PAD, section};
use crate::server::event::Usage;

pub(super) const LINE_HEIGHT: f32 = 24.0;
const NEARLY_FULL: f32 = 0.8;
const FULL: f32 = 0.9;

pub(super) fn grouped(count: u64) -> String {
    let digits = count.to_string();
    let mut shown = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            shown.push(',');
        }
        shown.push(digit);
    }
    shown
}

pub(in crate::ui) fn short(count: u64) -> String {
    match count {
        0..1_000 => count.to_string(),
        1_000..1_000_000 => format!("{}k", count / 1_000),
        _ => {
            let tenths = count / 100_000;
            match tenths % 10 {
                0 => format!("{}M", tenths / 10),
                rest => format!("{}.{rest}M", tenths / 10),
            }
        }
    }
}

pub(super) fn line() -> Div {
    div()
        .flex()
        .items_center()
        .h(px(LINE_HEIGHT))
        .px(px(ROW_PAD))
        .gap(px(ROW_GAP))
        .border_1()
        .border_color(transparent_black())
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
}

pub(super) fn context_section(usage: Usage) -> Div {
    let p = palette();
    let part = (usage.used as f32 / usage.size.max(1) as f32).clamp(0.0, 1.0);
    let tone = if part >= FULL {
        p.danger
    } else if part >= NEARLY_FULL {
        p.modified
    } else {
        p.text_dim
    };
    let percent = (part * 100.0).round();
    let (used, size) = (grouped(usage.used), grouped(usage.size));
    let shown = format!("{} / {}", short(usage.used), short(usage.size));
    let line = line()
        .id("details-context")
        .hoverable_tooltip(tip(format!(
            "Context: {percent}% used\n{used} of {size} tokens"
        )))
        .child(div().flex_none().text_color(p.text_dim).child("Context"))
        .child(div().flex_1().child(meter(part, tone)))
        .child(div().flex_none().text_color(p.text).child(shown));
    section().border_t_1().border_color(p.line).child(line)
}
