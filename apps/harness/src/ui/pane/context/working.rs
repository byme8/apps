use gpui::{AnyElement, Window, div, prelude::*, px};
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{palette, space, text};

use crate::thread::topics::Preparing;
use crate::ui::cards::tool_row::{HEIGHT, INSET, MARK_SIZE};
use crate::ui::pane::conversation::Conversation;
use crate::ui::pane::shown::{TEXT_PAD, TURN_GAP};

const LEFT: f32 = 4.0;

impl Conversation {
    pub(in crate::ui::pane) fn show_working(&mut self, is_working: bool) {
        if self.is_working == is_working {
            return;
        }
        let end = self.rows.len();
        self.list.splice(
            end..end + usize::from(self.is_working),
            usize::from(is_working),
        );
        self.is_working = is_working;
    }

    pub(in crate::ui::pane) fn working_row(
        &self,
        preparing: Preparing,
        window: &Window,
    ) -> AnyElement {
        let dim = palette().text_dim;
        window.request_animation_frame();
        let line = div()
            .my(px(INSET))
            .pl(px(LEFT))
            .min_h(px(HEIGHT))
            .flex()
            .items_center()
            .gap(px(space::ITEM_Y))
            .text_size(px(text::SMALL))
            .line_height(px(text::LINE_SMALL))
            .text_color(dim)
            .child(spinner(self.now(), MARK_SIZE, dim))
            .child(div().min_w_0().child(preparing.text()));
        div()
            .w_full()
            .min_w_0()
            .px(px(space::GUTTER))
            .pt(px(TURN_GAP + TEXT_PAD))
            .child(line)
            .into_any_element()
    }
}
