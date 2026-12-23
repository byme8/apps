use gpui::{Context, FocusHandle, Window};
use ui_kit_gpui::text_field;

use super::Requests;
use crate::ui::pane::Pane;

pub struct Message {
    pub field: FocusHandle,
    pub is_being_typed: bool,
    pub citations: usize,
}

pub fn in_a_field(window: &Window) -> bool {
    let focused = window.context_stack();
    focused
        .iter()
        .any(|context| context.contains(text_field::KEY_CONTEXT))
}

impl Requests {
    pub(super) fn settle_focus(
        &mut self,
        message: &Message,
        window: &mut Window,
        cx: &mut Context<Pane>,
    ) {
        let was_cited = message.citations > self.citations;
        self.citations = message.citations;
        let last = self.answering.take();
        if was_cited && last.is_some() {
            self.set_aside();
        }
        let left_field = last.is_some_and(|field| field.is_focused(window));
        let takes_focus = std::mem::take(&mut self.takes_focus);
        self.answering = self.focus_handle(cx);
        let wanted = match &self.answering {
            Some(field) => {
                let from_message = message.field.is_focused(window);
                (takes_focus || left_field || from_message).then(|| field.clone())
            }
            None => {
                let is_free = takes_focus && !in_a_field(window);
                (left_field || is_free).then(|| message.field.clone())
            }
        };
        if let Some(field) = wanted.filter(|field| !field.is_focused(window)) {
            cx.defer_in(window, move |_, window, cx| window.focus(&field, cx));
        }
    }
}
