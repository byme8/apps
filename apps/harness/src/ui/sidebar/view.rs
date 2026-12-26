use gpui::{AnyElement, Context, Div, Role, Window, div, list, prelude::*, px};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::scrollbar::scroll_area;
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::{button, labelled};

use super::filter::ADD_FOLDER;
use super::lines::{EMPTY_HEIGHT, Line, ROW_PAD, SIDE_MARGIN};
use super::settled::row::settled_thread;
use super::tree::dragging::receiving;
use super::{Sidebar, SidebarEvent, age, header, row};

const EMPTY_SECTION: &str = "No threads";
const EMPTY_GAP: f32 = 12.0;

fn empty_section() -> Div {
    div()
        .w_full()
        .h(px(EMPTY_HEIGHT))
        .flex()
        .items_center()
        .px(px(SIDE_MARGIN + ROW_PAD))
        .text_color(palette().text_dim)
        .child(EMPTY_SECTION)
}

impl Sidebar {
    fn drawn(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(line) = self.lines.get(at).copied() else {
            return div().into_any_element();
        };
        let look = row::Look {
            current: self.current().filter(|_| {
                let is_typed = self.search.read(cx).is_focused(window);
                self.focus.is_focused(window) || is_typed && self.is_searching(cx)
            }),
            active: self.active,
            can_drag: !self.is_searching(cx),
            is_settled: self.shows_settled(),
            has_ring: window.last_input_was_keyboard(),
            now: self.born.elapsed().as_secs_f64(),
            clock: age::now(),
        };
        let landing = self.landing(line);
        match line {
            Line::Header(at) => header::header(&self.sections[at], at, &look, landing, window, cx),
            Line::Thread(at, line) => {
                let row = &self.sections[at].rows[line];
                row::thread(row, &look, landing, window, cx)
            }
            Line::Settled(at, line) => {
                let row = &self.sections[at].rows[line];
                settled_thread(row, &look, window, cx)
            }
            Line::Empty => receiving(empty_section(), 0.0, landing, cx).into_any_element(),
        }
    }

    fn nothing(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.is_searching(cx) {
            return empty_note("No threads found").flex_1().into_any_element();
        }
        let add = labelled(button("sidebar-add-folder", ADD_FOLDER, true), ADD_FOLDER)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(SidebarEvent::AddFolder)));
        let note = if self.settled_count() > 0 {
            "All threads are settled."
        } else {
            "No threads yet"
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .items_center()
            .gap(px(EMPTY_GAP))
            .child(empty_note(note).pl_0())
            .child(add)
            .into_any_element()
    }

    fn reveal_when_laid_out(&mut self, window: &Window, cx: &mut Context<Self>) {
        if !self.is_laid_out && !self.lines.is_empty() {
            self.is_laid_out = true;
            cx.defer_in(window, |sidebar, _, cx| {
                sidebar.reveal();
                cx.notify();
            });
        }
    }
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        self.follow_drag(window, cx);
        self.reveal_when_laid_out(window, cx);
        let (tools, label) = if self.shows_settled() {
            (self.settled_head(window, cx), "Settled threads")
        } else {
            (self.tools(window, cx), "Threads")
        };
        let has_lines = !self.lines.is_empty();
        let body = if !self.is_listed {
            div().flex_1().into_any_element()
        } else if !has_lines && !self.shows_settled() {
            self.nothing(cx)
        } else {
            let lines = has_lines.then(|| {
                let lines = list(self.scroll.clone(), cx.processor(Self::drawn))
                    .flex_1()
                    .min_h_0();
                scroll_area("threads-area", self.scroll.clone(), lines)
            });
            let frame = div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .children(lines)
                .when(!has_lines, |d| d.child(self.nothing_settled(cx)));
            self.with_keys(frame, cx)
                .id("thread-tree")
                .role(Role::Tree)
                .aria_label(label)
                .into_any_element()
        };
        div()
            .size_full()
            .min_w_0()
            .flex()
            .flex_col()
            .bg(p.sidebar)
            .child(tools)
            .child(body)
            .children(self.settled_button(cx))
            .children(self.filter_layer(window, cx))
            .children(self.menu.as_ref().map(|(menu, _)| menu.clone()))
            .children(self.name_dialog())
    }
}
