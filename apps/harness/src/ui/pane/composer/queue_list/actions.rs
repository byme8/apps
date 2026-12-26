use gpui::{AnyElement, Context, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::text;
use ui_kit_gpui::widgets::{icon_button, labelled, quiet_glyph_button, tip};

use super::{ACTIONS_RIGHT, QueueEvent, QueueList};

const ACTION_HEIGHT: f32 = 24.0;
const ACTION_GAP: f32 = 2.0;

impl QueueList {
    pub(super) fn is_from_agent(&self, at: usize) -> bool {
        let message = self.messages.get(at);
        message.is_some_and(|message| message.from.is_some())
    }

    pub(super) fn actions(&self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let number = at + 1;
        let can_edit = self.editing.is_none();
        let can_steer = self.allowed.steer;
        let icon = |id: &'static str, glyph: char, name: &str, enabled: bool| {
            labelled(
                icon_button((id, at), glyph, None, enabled),
                format!("{name} waiting message {number}"),
            )
            .size(px(ACTION_HEIGHT))
            .tooltip(tip(name.to_string()))
        };
        let steer = self.allowed.has_steering.then(|| {
            let id = ("queue-steer", at);
            let steer = quiet_glyph_button(id, glyph::ARROW_UP, "Steer now", can_steer)
                .h(px(ACTION_HEIGHT))
                .text_size(px(text::SMALL));
            labelled(steer, format!("Steer waiting message {number} now")).when(can_steer, |b| {
                b.on_click(cx.listener(move |_, _, _, cx| cx.emit(QueueEvent::SteerNow(at))))
            })
        });
        let edit = (!self.is_from_agent(at)).then(|| {
            icon("queue-edit", glyph::PENCIL_SIMPLE, "Edit", can_edit).when(can_edit, |b| {
                b.on_click(cx.listener(move |_, _, _, cx| cx.emit(QueueEvent::Edit(at))))
            })
        });
        let remove = icon("queue-remove", glyph::X, "Remove", true)
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(QueueEvent::Remove(at))));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(ACTION_GAP))
            .pr(px(ACTIONS_RIGHT))
            .children(steer)
            .children(edit)
            .child(remove)
            .into_any_element()
    }
}
