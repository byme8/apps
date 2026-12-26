use gpui::{AnyElement, Context, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, radius, text};
use ui_kit_gpui::{glyph, icons};

use crate::harness::names::Names;
use crate::thread::message::Sender;
use crate::ui::pane::{Pane, PaneEvent};
use crate::ui::pressable::pressable;

const GLYPH: f32 = 14.0;
const GAP: f32 = 6.0;

pub fn heading(at: usize, sender: &Sender, names: &Names, cx: &mut Context<Pane>) -> AnyElement {
    let p = palette();
    let thread = sender.thread;
    let title = names.sender(sender).to_string();
    let line = div()
        .id(("agent-message-from", at))
        .max_w_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(GAP))
        .rounded(px(radius::ROW))
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .font_weight(theme::MEDIUM)
        .text_color(p.text_dim)
        .child(icons::glyph(glyph::CHAT, GLYPH, p.icon, cx))
        .child(div().min_w_0().truncate().child(title.clone()));
    if !names.holds(thread) {
        return line.into_any_element();
    }
    pressable(line, format!("Open the thread \u{201C}{title}\u{201D}"))
        .hover(move |s| s.bg(p.control_hover))
        .on_click(cx.listener(move |_, _, _, cx| cx.emit(PaneEvent::OpenThread(thread))))
        .into_any_element()
}
