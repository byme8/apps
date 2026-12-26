use gpui::{Context, Div, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, radius, text};
use ui_kit_gpui::{glyph, icons};

use super::super::Sidebar;
use super::super::lines::{ROW_PAD, SIDE_MARGIN};
use crate::ui::pressable::pressable;

const HEIGHT: f32 = 32.0;
const GAP: f32 = 10.0;
const SIGN: f32 = 16.0;
const EDGE: f32 = 1.0;

fn label(count: usize) -> String {
    match count {
        0 => "Settled, no threads".to_string(),
        1 => "Settled, 1 thread".to_string(),
        count => format!("Settled, {count} threads"),
    }
}

impl Sidebar {
    pub(in crate::ui::sidebar) fn settled_button(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !self.is_listed || self.shows_settled() {
            return None;
        }
        let p = palette();
        let count = self.settled_count();
        let number = (count > 0).then(|| {
            div()
                .flex_none()
                .text_size(px(text::SMALL))
                .text_color(p.text_dim)
                .child(count.to_string())
        });
        let name = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .font_weight(theme::MEDIUM)
            .text_size(px(text::READING))
            .text_color(p.text)
            .child("Settled");
        let button = pressable(div().id("sidebar-settled"), label(count))
            .w_full()
            .h(px(HEIGHT))
            .flex()
            .items_center()
            .gap(px(GAP))
            .px(px(ROW_PAD - EDGE))
            .rounded(px(radius::ROW))
            .hover(move |s| s.bg(p.control_hover))
            .child(icons::glyph(glyph::CHECK_CIRCLE, SIGN, p.icon_dim, cx))
            .child(name)
            .children(number)
            .on_click(cx.listener(|sidebar, _, window, cx| sidebar.open_settled(window, cx)));
        Some(div().flex_none().w_full().px(px(SIDE_MARGIN)).child(button))
    }
}
