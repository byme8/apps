use gpui::{AnyElement, Context, Div, MouseButton, Role, Window, deferred, div, prelude::*, px};
use ui_kit_gpui::filter_list::ROW_HEIGHT;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::snapshot;
use ui_kit_gpui::theme::{self, palette, radius, space, stroke, text};
use ui_kit_gpui::widgets::labelled_as;

use super::picker::{Picker, Row, Source};
use super::surface::{self, PANEL_INSET};
use crate::ui::pane::Pane;

const ROWS_SHOWN: f32 = 8.0;
const LIT_ALPHA: f32 = 0.08;
const READING: &str = "Reading files";
const NO_MATCH: &str = "No files match";
const CAPPED: &str = "Only the first 50,000 files are listed";

impl Picker {
    fn note(&self) -> Option<&'static str> {
        if self.source() != Some(Source::Files) {
            None
        } else if !self.files.is_read() {
            Some(READING)
        } else if self.rows.is_empty() {
            self.answered.then_some(NO_MATCH)
        } else {
            self.files.is_capped().then_some(CAPPED)
        }
    }

    fn list(&self, window: &Window, cx: &mut Context<Pane>) -> Div {
        let label = match self.source() {
            Some(Source::Files) => "Files",
            _ => "Commands",
        };
        let height = px(ROWS_SHOWN * ROW_HEIGHT).min(window.viewport_size().height / 2.0);
        let rows: Vec<AnyElement> = self
            .rows
            .iter()
            .enumerate()
            .map(|(at, row)| option(at, row, at == self.cursor, cx))
            .collect();
        let list = labelled_as(div().id("picker-rows"), Role::ListBox, label)
            .max_h(height)
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(rows);
        div()
            .relative()
            .flex()
            .flex_col()
            .child(list)
            .child(scrollbar("picker-bar", self.scroll.clone()))
    }

    pub fn render(&self, window: &Window, cx: &mut Context<Pane>) -> Option<AnyElement> {
        let note = self.note();
        let has_rows = !self.rows.is_empty();
        if !self.is_open() || !(has_rows || note.is_some()) {
            return None;
        }
        let list = has_rows.then(|| self.list(window, cx));
        let panel = surface::upper_panel()
            .p(px(space::POPOVER_PAD))
            .children(list)
            .children(note.map(note_line))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_mouse_down_out(cx.listener(|pane, _, _, cx| pane.close_picker(cx)));
        let above = div()
            .absolute()
            .bottom_full()
            .mb(px(stroke::HAIRLINE))
            .left(px(PANEL_INSET - stroke::HAIRLINE))
            .right(px(PANEL_INSET - stroke::HAIRLINE))
            .child(panel);
        Some(deferred(above).with_priority(1).into_any_element())
    }
}

fn note_line(note: &'static str) -> Div {
    div()
        .px(px(space::ITEM_X))
        .py(px(space::ITEM_Y))
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(palette().text_dim)
        .child(note)
}

fn option(at: usize, row: &Row, is_selected: bool, cx: &mut Context<Pane>) -> AnyElement {
    let p = palette();
    let state = if is_selected { " selected" } else { "" };
    let tag = snapshot::tag(format!("picker row \"{}\"{state}", row.name));
    let name = div()
        .flex_none()
        .max_w_1_2()
        .truncate()
        .font_weight(theme::MEDIUM)
        .text_color(p.text)
        .child(row.name.clone());
    let detail = div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_color(p.text_dim)
        .child(row.detail.clone());
    let lit = theme::tint(p.text, LIT_ALPHA);
    labelled_as(div().id(at), Role::ListBoxOption, row.name.clone())
        .aria_selected(is_selected)
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .w_full()
        .h(px(ROW_HEIGHT))
        .px(px(space::ITEM_X))
        .rounded(px(radius::BUTTON))
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .hover(move |s| s.bg(lit))
        .when(is_selected, |row| row.bg(lit))
        .child(name)
        .child(detail)
        .children(tag)
        .on_click(cx.listener(move |pane, _, window, cx| pane.take_row(at, window, cx)))
        .into_any_element()
}
