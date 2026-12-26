use gpui::{AnyElement, Context, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{labelled, primary_button, tip};

use super::Shell;
use crate::ui::new_thread::NEW_THREAD_TIP;

impl Shell {
    pub(super) fn unknown_agent(&self) -> Option<&str> {
        let record = self.store.thread(self.active?)?;
        self.is_unknown(record).then_some(record.harness.as_str())
    }

    pub(super) fn without_pane(&self, cx: &mut Context<Self>) -> AnyElement {
        let area = div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(space::CARD_PAD))
            .track_focus(&self.focus);
        if let Some(agent) = self.unknown_agent() {
            let why = format!("This version of Harness does not know the agent {agent}.");
            return area
                .text_color(palette().text_dim)
                .child(why)
                .into_any_element();
        }
        if self.active.is_some() || !self.store.is_listed() {
            return area.into_any_element();
        }
        let start = primary_button("empty-new-thread", "New thread", palette().primary, true);
        let start = labelled(start, "New thread")
            .tooltip(tip(NEW_THREAD_TIP))
            .on_click(cx.listener(|shell, _, window, cx| shell.start_here(window, cx)));
        area.child(start).into_any_element()
    }
}
