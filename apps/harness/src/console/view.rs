use gpui::{Context, Div, Window, div, prelude::*, px};
use ui_kit_gpui::focus::tab_order;
use ui_kit_gpui::scrollbar::scroll_area;
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::{chrome, inspect};

use super::Console;
use super::parts::heading;
use super::window::{CloseConsole, TITLE, key_context};

const ACTING: usize = 1;
const RUNNING: usize = 2;

impl Console {
    fn acting_section(&self, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_X))
            .child(heading("Act as the agent"))
            .child(self.kinds(cx))
            .children(self.open_form(cx))
    }

    pub fn show_form(&self) {
        self.scroll.scroll_to_item(ACTING);
    }

    pub fn show_running(&self) {
        self.scroll.scroll_to_item(RUNNING);
    }

    pub fn show_log(&self) {
        let state = &self.desk().state;
        let runs = !state.requests.is_empty() || !state.tools.is_empty();
        self.scroll.scroll_to_item(RUNNING + usize::from(runs));
    }

    pub fn follow_log(&self) {
        let end = self.scroll.max_offset().y;
        if end > px(0.0) && -self.scroll.offset().y >= end - px(1.0) {
            self.scroll.scroll_to_bottom();
        }
    }
}

fn section(content: Div) -> Div {
    div()
        .flex_none()
        .w_full()
        .px(px(space::CARD_PAD))
        .pb(px(space::WINDOW_MARGIN))
        .child(content)
}

impl Render for Console {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        inspect::begin_frame(false, cx);
        let p = palette();
        let title = chrome::title_content().child(chrome::breadcrumb(&[TITLE]));
        let scrolled = div()
            .id("console-page")
            .w_full()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .pt(px(space::INSET_PAD))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(section(self.scenario_section(cx)))
            .child(section(self.acting_section(cx)))
            .children(self.running_section(cx).map(section))
            .child(section(self.log_section(cx)));
        let page = scroll_area("console-scroll", self.scroll.clone(), scrolled);
        let root = div()
            .id("console")
            .key_context(key_context())
            .on_action(|_: &CloseConsole, window, _| window.remove_window())
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.canvas)
            .font_family(theme::fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .line_height(px(text::LINE_BODY))
            .text_color(p.text)
            .child(chrome::title_bar(title, &self.title, window))
            .child(self.state_line(cx))
            .child(page)
            .child(self.reply_area(cx));
        tab_order(root)
            .children(self.reply.menu())
            .child(chrome::window_edges(window))
    }
}
