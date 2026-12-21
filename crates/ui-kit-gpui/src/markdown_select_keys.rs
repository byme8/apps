use gpui::{AnyElement, ClipboardItem, Context, KeyDownEvent, Window, canvas, prelude::*};

use crate::markdown_select::{
    ClearMarkdownText, CopyMarkdownText, MarkdownText, MarkdownTextEvent, SelectAllMarkdownText,
    Selection,
};

impl MarkdownText {
    pub(crate) fn copy(&mut self, _: &CopyMarkdownText, _: &mut Window, cx: &mut Context<Self>) {
        match self.selected_text() {
            Some(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
            None => cx.propagate(),
        }
    }

    pub(crate) fn select_all(
        &mut self,
        _: &SelectAllMarkdownText,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.flat.text.is_empty() {
            return;
        }
        self.selection = Some(Selection {
            anchor: 0,
            head: self.flat.text.len(),
        });
        self.released = None;
        cx.emit(MarkdownTextEvent::Selected);
        cx.notify();
    }

    pub(crate) fn clear(&mut self, _: &ClearMarkdownText, _: &mut Window, cx: &mut Context<Self>) {
        if self.selection.is_some() {
            self.clear_selection(cx);
        } else {
            cx.propagate();
        }
    }

    pub(crate) fn key_down(
        &mut self,
        e: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let held = e.keystroke.modifiers;
        let printable = e
            .keystroke
            .key_char
            .as_ref()
            .is_some_and(|typed| !typed.chars().any(char::is_control));
        if !printable
            || held.control
            || held.platform
            || held.function
            || !self.focus.is_focused(window)
        {
            return;
        }
        let Some(before) = self.before.take() else {
            return;
        };
        window.focus(&before, cx);
        cx.stop_propagation();
        let keystroke = e.keystroke.clone();
        window.defer(cx, move |window, cx| {
            window.dispatch_keystroke(keystroke, cx);
        });
    }

    pub(crate) fn focus_node(&self) -> AnyElement {
        let focus = self.focus.clone();
        canvas(
            move |_, window, cx| window.set_focus_handle(&focus, cx),
            |_, (), _, _| (),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_0()
        .into_any_element()
    }
}
