use gpui::{Context, IntoElement, MouseButton, Render, Window, div, prelude::*};
use ui_kit_gpui::theme::palette;

use crate::element::TerminalElement;
use crate::keys::{Copy, KEY_CONTEXT, Paste};
use crate::terminal::Terminal;

impl Render for Terminal {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("terminal")
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .size_full()
            .overflow_hidden()
            .bg(palette().canvas)
            .on_action(cx.listener(|t, _: &Copy, _, cx| {
                t.copy(cx);
            }))
            .on_action(cx.listener(|t, _: &Paste, _, cx| t.paste(cx)))
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::mouse_up))
            .on_scroll(cx.listener(Self::scroll_wheel))
            .child(TerminalElement {
                terminal: cx.entity(),
            })
    }
}
