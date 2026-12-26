use gpui::{Context, Div, Window, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::{self, palette, text};
use ui_kit_gpui::widgets::{icon_button, labelled, tip};

use super::super::Sidebar;
use super::super::lines::{ROW_PAD, SIDE_MARGIN};

const BACK: &str = "Back to the threads";
const NOTHING: &str = "Nothing is settled. A settled thread leaves the list and is kept here.";
const NOT_FOUND: &str = "No threads found";
const GAP: f32 = 4.0;
const NOTE_TOP: f32 = 12.0;

impl Sidebar {
    pub(in crate::ui::sidebar) fn settled_head(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = palette();
        let count = self.settled_count();
        let number = (count > 0).then(|| {
            div()
                .flex_none()
                .pr(px(ROW_PAD))
                .text_size(px(text::SMALL))
                .text_color(p.text_dim)
                .child(count.to_string())
        });
        let back = icon_button("settled-back", glyph::CARET_LEFT, None, true);
        let back = labelled(back, BACK)
            .tooltip(tip(BACK))
            .on_click(cx.listener(|sidebar, _, window, cx| sidebar.leave_settled(window, cx)));
        let title = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .font_weight(theme::MEDIUM)
            .text_size(px(text::READING))
            .text_color(p.text)
            .child("Settled");
        let top = div()
            .flex()
            .items_center()
            .gap(px(GAP))
            .p(px(SIDE_MARGIN))
            .child(back)
            .child(title)
            .children(number);
        let search = div()
            .flex()
            .px(px(SIDE_MARGIN))
            .pb(px(SIDE_MARGIN))
            .child(self.search_box(window, cx));
        div().flex().flex_col().flex_none().child(top).child(search)
    }

    pub(in crate::ui::sidebar) fn nothing_settled(&self, cx: &Context<Self>) -> Div {
        let note = if self.is_searching(cx) {
            NOT_FOUND
        } else {
            NOTHING
        };
        div()
            .px(px(SIDE_MARGIN + ROW_PAD))
            .pt(px(NOTE_TOP))
            .text_size(px(text::BODY))
            .line_height(px(text::LINE_BODY))
            .text_color(palette().text_dim)
            .child(note)
    }
}
