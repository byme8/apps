use gpui::{App, Div, SharedString, div, prelude::*, px};
use ui_kit_gpui::icons::glyph;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::{Tween, ease};
use ui_kit_gpui::theme::{palette, radius, space, text};
use ui_kit_gpui::widgets::keycap;

use crate::launcher::Launcher;
use crate::result_row::{CONTENT_X, ICON_GAP, ROW_HEIGHT};

pub const LIST_PAD_Y: f32 = 6.0;
pub const GLIDE: f64 = 0.08;
const OPEN: f64 = 0.20;
const RISE: f32 = 6.0;
const SEARCH_HEIGHT: f32 = 56.0;
const SEARCH_FIELD_HEIGHT: f32 = 36.0;
const SEARCH_PAD_X: f32 = 8.0;
const SEARCH_GLYPH: f32 = 16.0;
const FOOTER_HEIGHT: f32 = 36.0;
const HINT_GAP: f32 = 6.0;
const HINT_PAIR_GAP: f32 = 14.0;

fn hint(key: &'static str, does: &'static str) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(HINT_GAP))
        .child(keycap(key))
        .child(does)
}

impl Launcher {
    pub fn move_highlight(&mut self, glide: bool) {
        let to = self.selected as f64;
        if glide {
            self.highlight.set(to, self.clock());
        } else {
            self.highlight = Tween::new(to, GLIDE);
        }
    }

    pub fn in_motion(&self) -> bool {
        let now = self.clock();
        self.highlight.moving(now) || now - self.opened < OPEN
    }

    pub fn entrance(&self) -> Div {
        let shown = ease(self.clock() - self.opened, OPEN);
        div()
            .relative()
            .top(px((1.0 - shown) * RISE))
            .size_full()
            .flex()
            .flex_col()
            .opacity(shown)
    }

    pub fn highlight_bar(&self) -> Div {
        let row = self.highlight.value(self.clock()) as f32;
        div()
            .absolute()
            .top(px(LIST_PAD_Y + row * ROW_HEIGHT + space::ROW_INSET_Y))
            .left(px(space::ROW_INSET_X))
            .right(px(space::ROW_INSET_X))
            .h(px(ROW_HEIGHT - 2.0 * space::ROW_INSET_Y))
            .rounded(px(radius::ROW))
            .bg(palette().select)
    }

    pub fn search_bar(&self, cx: &App) -> Div {
        let p = palette();
        let field = div()
            .flex()
            .items_center()
            .gap(px(ICON_GAP))
            .w_full()
            .h(px(SEARCH_FIELD_HEIGHT))
            .px(px(CONTENT_X - SEARCH_PAD_X - 1.0))
            .rounded(px(radius::BUTTON))
            .border_1()
            .border_color(p.line)
            .bg(ui_kit_gpui::suite::glow_field());
        let bar = div()
            .flex_none()
            .flex()
            .items_center()
            .h(px(SEARCH_HEIGHT))
            .px(px(SEARCH_PAD_X))
            .border_b_1()
            .border_color(p.line)
            .bg(ui_kit_gpui::suite::glow());
        bar.child(
            field
                .child(
                    div()
                        .flex_none()
                        .size(px(crate::icons::SIZE_PX))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(glyph(
                            crate::icons::MAGNIFYING_GLASS,
                            SEARCH_GLYPH,
                            p.icon_dim,
                            cx,
                        )),
                )
                .child(div().flex_1().min_w_0().child(self.search.clone())),
        )
    }

    pub fn footer(&self) -> Div {
        let p = palette();
        let (status, color) = match &self.note {
            Some(note) => (note.clone(), p.danger_text),
            None if self.scanning && self.apps.is_empty() => {
                ("Indexing apps...".into(), p.text_dim)
            }
            None => (SharedString::from(self.result_summary()), p.text_dim),
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(space::ITEM_X))
            .h(px(FOOTER_HEIGHT))
            .px(px(CONTENT_X))
            .border_t_1()
            .border_color(p.line)
            .bg(p.panel)
            .text_size(px(text::SMALL))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(color)
                    .child(status)
                    .inspect_as("status"),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(HINT_PAIR_GAP))
                    .text_color(p.text_dim)
                    .child(hint("Enter", "Open"))
                    .child(hint("Esc", "Close")),
            )
    }
}
