use gpui::{AnyElement, FontWeight, div, prelude::*, px};

use crate::markdown::{Align, Inline};
use crate::markdown_tones::table_edge;
use crate::markdown_view::Paint;
use crate::markdown_view_blocks::{CELL_PAD_X, CELL_PAD_Y, HEAD_PAD_Y};
use crate::theme::{self, text};

impl Paint {
    pub(crate) fn table(
        &mut self,
        align: &[Align],
        head: &[Inline],
        rows: &[Vec<Inline>],
    ) -> AnyElement {
        let columns = table_columns(align, head);
        let widths = self.column_widths(columns, head, rows);
        let mut row = |cells: &[Inline], header: bool| {
            let (weight, pad_y) = if header {
                (theme::STRONG, HEAD_PAD_Y)
            } else {
                (theme::REGULAR, CELL_PAD_Y)
            };
            div()
                .w_full()
                .flex()
                .border_b_1()
                .border_color(table_edge())
                .children((0..columns).map(|c| {
                    let content = cells.get(c).map(|spans| self.inline(spans, weight));
                    let (left, right) = side_pads(c, columns);
                    let mut cell = div()
                        .flex_basis(px(0.0))
                        .min_w_0()
                        .py(px(pad_y))
                        .pl(px(left))
                        .pr(px(right))
                        .children(content);
                    cell.style().flex_grow = Some(widths[c]);
                    match align.get(c) {
                        Some(Align::Center) => cell.text_center(),
                        Some(Align::Right) => cell.text_right(),
                        _ => cell,
                    }
                }))
                .into_any_element()
        };
        let mut out = vec![row(head, true)];
        out.extend(rows.iter().map(|cells| row(cells, false)));
        div()
            .w_full()
            .flex()
            .flex_col()
            .children(out)
            .into_any_element()
    }

    fn column_widths(&self, columns: usize, head: &[Inline], rows: &[Vec<Inline>]) -> Vec<f32> {
        (0..columns)
            .map(|c| {
                let title = head.get(c).map(|cell| self.text_width(cell, theme::STRONG));
                let widest = rows
                    .iter()
                    .filter_map(|cells| cells.get(c))
                    .map(|cell| self.text_width(cell, theme::REGULAR))
                    .fold(title.unwrap_or(0.0), f32::max);
                let (left, right) = side_pads(c, columns);
                (widest + left + right).max(1.0)
            })
            .collect()
    }

    fn text_width(&self, spans: &Inline, weight: FontWeight) -> f32 {
        let size = px(text::READING);
        spans
            .iter()
            .map(|span| {
                let face = self.metrics.resolve_font(&self.face(span.style, weight));
                let advances = span.text.chars().map(|ch| {
                    self.metrics
                        .advance(face, size, ch)
                        .map_or_else(|_| text::READING, |advance| f32::from(advance.width))
                });
                advances.sum::<f32>()
            })
            .sum()
    }
}

pub(crate) fn table_columns(align: &[Align], head: &[Inline]) -> usize {
    align.len().max(head.len()).max(1)
}

fn side_pads(column: usize, columns: usize) -> (f32, f32) {
    let left = if column > 0 { CELL_PAD_X } else { 0.0 };
    let right = if column + 1 < columns {
        CELL_PAD_X
    } else {
        0.0
    };
    (left, right)
}
