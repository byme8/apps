use gpui::{Div, Window, div, prelude::*, px};
use ui_kit_gpui::theme::{REGULAR, STRONG, palette, text};
use ui_kit_gpui::widgets::{tip, value_pair};

use super::detail::PANE_PAD;
use super::figures;
use super::list::list_width;
use crate::shell::Shell;

pub const MAX_FIGURE_COLUMNS: u16 = 4;
pub const FIGURE_MIN_WIDTH: f32 = 120.0;
pub const FIGURE_ROW_GAP: f32 = 10.0;
pub const FIGURE_LIVE_SIZE: f32 = 15.0;
const WIDE_SPAN: u16 = 2;

impl Shell {
    pub fn detail_width(&self, window: &Window) -> f32 {
        let measured = f32::from(self.perf.detail_scroll.bounds().size.width);
        let outer = if measured > 0.0 {
            measured
        } else {
            f32::from(window.viewport_size().width)
                - ui_kit_gpui::rail::RAIL_WIDTH
                - list_width(window)
        };
        outer - 2.0 * PANE_PAD
    }

    pub fn figure_grid(&self, live: bool, window: &Window) -> Option<Div> {
        let p = palette();
        let m = self.perf.machine.as_ref()?;
        let key = self.perf.selected;
        let list: Vec<_> = figures::figures(key, self.perf.latest(key), m)
            .into_iter()
            .filter(|f| f.live == live)
            .collect();
        if list.is_empty() {
            return None;
        }
        let width = self.detail_width(window);
        let columns = (((width + FIGURE_ROW_GAP) / (FIGURE_MIN_WIDTH + FIGURE_ROW_GAP)).floor()
            as u16)
            .clamp(1, MAX_FIGURE_COLUMNS);
        Some(
            div()
                .grid()
                .grid_cols(columns)
                .gap(px(FIGURE_ROW_GAP))
                .children(list.into_iter().enumerate().map(|(i, f)| {
                    let value = if f.wide {
                        div()
                            .id(("figure", i))
                            .truncate()
                            .text_size(px(text::ROW_NUMBER))
                            .text_color(p.text)
                            .hoverable_tooltip(tip(f.number.clone()))
                            .child(f.number)
                            .into_any_element()
                    } else if live {
                        value_pair(f.number, f.unit, FIGURE_LIVE_SIZE, STRONG)
                            .text_color(p.text_strong)
                            .into_any_element()
                    } else {
                        value_pair(f.number, f.unit, text::ROW_NUMBER, REGULAR)
                            .text_color(p.text)
                            .into_any_element()
                    };
                    div()
                        .when(f.wide, |d| d.col_span(WIDE_SPAN.min(columns)))
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(px(text::SMALL))
                                .text_color(p.text_dim)
                                .child(f.label),
                        )
                        .child(div().min_w_0().overflow_hidden().child(value))
                })),
        )
    }
}
