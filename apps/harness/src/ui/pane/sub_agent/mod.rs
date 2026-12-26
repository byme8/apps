mod foot;
mod head;
mod keys;
pub(super) mod source;

use gpui::{AnyElement, Context, FocusHandle, Focusable, Window, div, prelude::*};
use ui_kit_gpui::theme::palette;

use super::conversation::Conversation;
use super::{Pane, PaneEvent};
use crate::ui::cite::target::Target;
pub use keys::bind_keys;
use source::Source;

pub struct View {
    pub(super) conversation: Conversation,
    pub(super) focus: FocusHandle,
    pub selected: Option<Target>,
}

impl Pane {
    pub(in crate::ui) fn drawn_conversation(&mut self) -> &mut Conversation {
        match &mut self.sub_agent {
            Some(view) => &mut view.conversation,
            None => &mut self.conversation,
        }
    }

    pub fn show_sub_agent(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let opened = self.thread.opened_sub_agent();
        let is_open = opened.is_some_and(|run| run.about.id == id);
        if !is_open && self.thread.open_sub_agent(id) {
            self.sub_agent = Some(View {
                conversation: Conversation::new(),
                focus: cx.focus_handle(),
                selected: None,
            });
            cx.emit(PaneEvent::Changed);
            cx.notify();
        }
        if let Some(view) = &self.sub_agent {
            window.focus(&view.focus, cx);
        }
    }

    pub fn close_sub_agent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(view) = &self.sub_agent else {
            return;
        };
        if view.focus.contains_focused(window, cx) {
            self.back_to_thread(None, window, cx);
        } else {
            self.leave_sub_agent(cx);
        }
    }

    pub(super) fn back_to_thread(
        &mut self,
        request: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.leave_sub_agent(cx);
        if let Some(request) = request {
            self.requests.show(request);
        }
        window.focus(&self.focus_handle(cx), cx);
    }

    fn leave_sub_agent(&mut self, cx: &mut Context<Self>) {
        self.sub_agent = None;
        self.thread.leave_sub_agent();
        cx.emit(PaneEvent::Changed);
        cx.notify();
    }

    pub(super) fn sub_agent_view(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let view = self.sub_agent.as_mut()?;
        let run = self.thread.opened_sub_agent()?;
        view.conversation
            .sync(&Source::of_run(&self.thread, run), cx);
        let root = div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(palette().canvas)
            .child(head::render(&run.about, window, cx))
            .child(view.conversation.render(cx))
            .child(foot::render(&self.thread, run, cx));
        Some(keys::with_keys(root, &view.focus, cx).into_any_element())
    }
}
