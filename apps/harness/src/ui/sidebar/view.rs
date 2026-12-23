use gpui::{AnyElement, Context, Div, Role, Window, div, list, prelude::*, px, transparent_black};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::scrollbar::scroll_area;
use ui_kit_gpui::theme::{palette, radius, space, text};
use ui_kit_gpui::widgets::{button, labelled, tip};
use ui_kit_gpui::{glyph, icons};

use super::lines::{EMPTY_HEIGHT, Line, ROW_PAD, SIDE_MARGIN};
use super::{Sidebar, SidebarEvent, age, header, row};
use crate::ui::new_thread::NEW_THREAD_TIP;

const EMPTY_SECTION: &str = "No threads";
const PLUS: f32 = 16.0;
const NEW_PAD: f32 = 8.0;
const NEW_GAP: f32 = 8.0;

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
            current: self.current().filter(|_| self.focus.is_focused(window)),
            active: self.active,
            has_ring: window.last_input_was_keyboard(),
            now: self.born.elapsed().as_secs_f64(),
            clock: age::now(),
        };
        match line {
            Line::Header(at) => header::header(&self.sections[at], at, &look, window, cx),
            Line::Thread(at, line) => row::thread(&self.sections[at].rows[line], &look, window, cx),
            Line::Empty => empty_section().into_any_element(),
        }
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
        self.reveal_when_laid_out(window, cx);
        let new_thread = labelled(
            button("sidebar-new-thread", "New thread", self.is_listed),
            "New thread",
        )
        .w_full()
        .h(px(space::WIDE_BUTTON_HEIGHT))
        .px(px(NEW_PAD))
        .rounded(px(radius::ROW))
        .gap(px(NEW_GAP))
        .flex_row_reverse()
        .justify_start()
        .bg(transparent_black())
        .border_color(transparent_black())
        .shadow_none()
        .text_size(px(text::READING))
        .child(icons::glyph(glyph::PLUS, PLUS, p.icon, cx))
        .tooltip(tip(NEW_THREAD_TIP))
        .on_click(cx.listener(|_, _, _, cx| cx.emit(SidebarEvent::NewThread)));
        let body = if !self.is_listed {
            div().into_any_element()
        } else if self.lines.is_empty() {
            empty_note("No threads yet").into_any_element()
        } else {
            let lines = list(self.scroll.clone(), cx.processor(Self::drawn))
                .flex_1()
                .min_h_0();
            let frame = div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .child(scroll_area("threads-area", self.scroll.clone(), lines));
            self.with_keys(frame, cx)
                .id("thread-tree")
                .role(Role::Tree)
                .aria_label("Threads")
                .into_any_element()
        };
        div()
            .size_full()
            .min_w_0()
            .flex()
            .flex_col()
            .bg(p.sidebar)
            .child(div().flex_none().p(px(SIDE_MARGIN)).child(new_thread))
            .child(body)
            .children(self.menu.as_ref().map(|(menu, _)| menu.clone()))
            .children(self.name_dialog())
    }
}
