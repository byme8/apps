mod asked;

use std::time::Instant;

use gpui::{Context, EventEmitter, ScrollHandle, Window, div, prelude::*, px};
use ui_kit_gpui::dialog::{
    actions, backdrop, body, confirm_panel, fade_in, item_list_rows_scrolled, subtitle,
};
use ui_kit_gpui::dialog_focus::DialogFocus;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{button, labelled, primary_button};

pub use asked::{Asked, Below, Named};

const MAX_ROWS: usize = 8;

pub enum CloseDialogEvent {
    Confirmed,
    OnlyThis,
    Cancelled,
}

pub struct CloseDialog {
    asked: Asked,
    focus: DialogFocus,
    text: ScrollHandle,
    rows: ScrollHandle,
    born: Instant,
    opened: Option<f64>,
}

impl EventEmitter<CloseDialogEvent> for CloseDialog {}

impl CloseDialog {
    pub fn new(asked: Asked, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut focus = DialogFocus::new(cx);
        focus.open(None, window, cx);
        Self {
            asked,
            focus,
            text: ScrollHandle::new(),
            rows: ScrollHandle::new(),
            born: Instant::now(),
            opened: None,
        }
    }

    fn finish(&mut self, event: CloseDialogEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.close(window, cx);
        cx.emit(event);
    }

    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finish(CloseDialogEvent::Cancelled, window, cx);
    }
}

impl Render for CloseDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.born.elapsed().as_secs_f64();
        let alpha = fade_in(&mut self.opened, true, now, window);
        let about = self.asked.about();
        let (gap, color) = if about.is_some() {
            (space::INSET_PAD, palette().text)
        } else {
            (space::ITEM_X, palette().text_dim)
        };
        let sentences = div()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_Y))
            .text_color(color)
            .children(self.asked.sentences());
        let cancel = labelled(button("close-dialog-cancel", "Cancel", true), "Cancel")
            .track_focus(self.focus.initial())
            .on_click(cx.listener(|dialog, _, window, cx| dialog.cancel(window, cx)));
        let only_this = self.asked.only_this().map(|label| {
            labelled(button("close-dialog-only-this", label, true), label).on_click(cx.listener(
                |dialog, _, window, cx| {
                    dialog.finish(CloseDialogEvent::OnlyThis, window, cx);
                },
            ))
        });
        let label = self.asked.confirm();
        let fill = self.asked.fill();
        let confirm = labelled(
            primary_button("close-dialog-confirm", label.clone(), fill, true),
            label,
        )
        .on_click(cx.listener(|dialog, _, window, cx| {
            dialog.finish(CloseDialogEvent::Confirmed, window, cx);
        }));
        let listed = self.asked.listed().map(|rows| {
            item_list_rows_scrolled("close-dialog-threads", rows, MAX_ROWS, &self.rows)
        });
        let panel = confirm_panel("close-dialog", self.asked.title())
            .debug_selector(|| self.asked.spelled())
            .on_click(|_, _, cx| cx.stop_propagation())
            .children(about.map(subtitle))
            .child(body("close-dialog-text", &self.text, sentences).mt(px(gap)))
            .children(listed)
            .child(actions().child(cancel).children(only_this).child(confirm));
        let panel = self.focus.scope(
            panel,
            cx.listener(|dialog, _, window, cx| dialog.cancel(window, cx)),
        );
        backdrop("close-dialog-backdrop", alpha, panel)
            .on_click(cx.listener(|dialog, _, window, cx| dialog.cancel(window, cx)))
    }
}
