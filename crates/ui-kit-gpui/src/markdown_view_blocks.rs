use gpui::{AnyElement, Div, Rgba, canvas, div, prelude::*, px, relative};

use crate::icons::paint_tick;
use crate::markdown::{Block, Inline, Item};
use crate::markdown_tones::{code_edge, quote_edge, rule_color, task_tones};
use crate::markdown_view::Paint;
use crate::theme::{self, palette, radius, stroke, text};

pub const HEADING_SIZES: [f32; 6] = [
    text::HEADING,
    18.0,
    text::SECTION,
    text::READING,
    text::READING,
    text::READING,
];
pub const HEADING_LINE: f32 = 1.3;
pub const HEADING_ABOVE: f32 = 20.0;
pub const BLOCK_GAP: f32 = 10.4;
pub const LIST_GAP: f32 = 4.0;
pub const MARKER_WIDTH: f32 = 16.0;
pub const MARKER_GAP: f32 = 4.0;
pub const MARKER_DIGIT: f32 = 9.0;
pub const TASK_BOX: f32 = 13.0;
pub const TASK_GAP: f32 = 9.0;
pub const CODE_LINE: f32 = 19.25;
pub const BULLET: f32 = 5.0;
pub const BULLET_RIGHT: f32 = 8.0;
pub const QUOTE_PAD: f32 = 12.8;
pub const CODE_PAD_X: f32 = 14.4;
pub const CODE_PAD_Y: f32 = 12.8;
pub const CELL_PAD_X: f32 = 12.0;
pub const CELL_PAD_Y: f32 = 7.2;
pub const HEAD_PAD_Y: f32 = 8.8;

impl Paint {
    pub(crate) fn blocks(&mut self, blocks: &[Block]) -> Vec<AnyElement> {
        blocks
            .iter()
            .enumerate()
            .map(|(i, block)| self.block(block, i == 0))
            .collect()
    }

    fn block(&mut self, block: &Block, first: bool) -> AnyElement {
        match block {
            Block::Heading { level, text } => self.heading(*level, text, first),
            Block::Paragraph(spans) => self.inline(spans, theme::REGULAR),
            Block::List { start, items } => self.list(*start, items),
            Block::Quote(blocks) => self.quote(blocks),
            Block::Code { text, .. } => self.code(text),
            Block::Table { align, head, rows } => self.table(align, head, rows),
            Block::Rule => div()
                .w_full()
                .h(px(stroke::HAIRLINE))
                .bg(rule_color())
                .into_any_element(),
        }
    }

    fn stack(&mut self, blocks: &[Block]) -> Div {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(BLOCK_GAP))
            .children(self.blocks(blocks))
    }

    fn heading(&mut self, level: u8, spans: &Inline, first: bool) -> AnyElement {
        let p = palette();
        let at = usize::from(level.clamp(1, 6)) - 1;
        let color = if level == 6 { p.text_dim } else { p.text };
        div()
            .w_full()
            .when(!first, |d| d.mt(px(HEADING_ABOVE - BLOCK_GAP)))
            .text_size(px(HEADING_SIZES[at]))
            .line_height(relative(HEADING_LINE))
            .child(self.inline_colored(spans, color, theme::STRONG))
            .into_any_element()
    }

    fn list(&mut self, start: Option<u64>, items: &[Item]) -> AnyElement {
        let marker_width = marker_width(start, items.len());
        let rows: Vec<AnyElement> = items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let marker = match (item.task, start) {
                    (Some(done), _) => task_box(done),
                    (None, Some(first)) => div()
                        .child(format!("{}.", first + i as u64))
                        .into_any_element(),
                    (None, None) => bullet(self.color),
                };
                let (width, gap) = if item.task.is_some() {
                    (TASK_BOX, TASK_GAP)
                } else {
                    (marker_width, MARKER_GAP)
                };
                let ends_in_list = matches!(item.blocks.last(), Some(Block::List { .. }));
                div()
                    .w_full()
                    .flex()
                    .gap(px(gap))
                    .when(ends_in_list && i + 1 < items.len(), |row| {
                        row.pb(px(BLOCK_GAP - LIST_GAP))
                    })
                    .child(
                        div()
                            .flex_none()
                            .w(px(width))
                            .flex()
                            .justify_end()
                            .child(marker),
                    )
                    .child(self.stack(&item.blocks))
                    .into_any_element()
            })
            .collect();
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(LIST_GAP))
            .children(rows)
            .into_any_element()
    }

    fn quote(&mut self, blocks: &[Block]) -> AnyElement {
        div()
            .w_full()
            .flex()
            .border_l_2()
            .border_color(quote_edge())
            .pl(px(QUOTE_PAD))
            .child(self.stack(blocks))
            .into_any_element()
    }

    fn code(&mut self, code: &str) -> AnyElement {
        let p = palette();
        let block = div()
            .id(self.id("markdown-code"))
            .w_full()
            .flex()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .px(px(CODE_PAD_X))
            .py(px(CODE_PAD_Y))
            .rounded(px(radius::BUTTON))
            .border_1()
            .border_color(code_edge())
            .bg(p.panel)
            .font_family(self.mono.clone())
            .text_size(px(text::READING))
            .line_height(px(CODE_LINE))
            .text_color(p.text)
            .whitespace_nowrap()
            .child(div().flex_none().children(self.plain(code)))
            .into_any_element();
        match &self.select {
            Some(select) => select.copied_by_button(block),
            None => block,
        }
    }
}

fn marker_width(start: Option<u64>, items: usize) -> f32 {
    let last = start.map_or(0, |first| first + items as u64);
    let digits = last.saturating_sub(1).max(1).ilog10() + 1;
    MARKER_WIDTH.max(MARKER_DIGIT * digits as f32 + MARKER_GAP)
}

fn bullet(color: Rgba) -> AnyElement {
    div()
        .flex_none()
        .mt(px((text::LINE_READING - BULLET) / 2.0))
        .mr(px(BULLET_RIGHT))
        .size(px(BULLET))
        .rounded_full()
        .bg(color)
        .into_any_element()
}

fn task_box(done: bool) -> AnyElement {
    let tones = task_tones(done);
    div()
        .flex_none()
        .mt(px((text::LINE_READING - TASK_BOX) / 2.0))
        .size(px(TASK_BOX))
        .rounded(px(radius::MARK))
        .border_1()
        .border_color(tones.edge)
        .bg(tones.fill)
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    if done {
                        paint_tick(window, bounds.center(), tones.tick);
                    }
                },
            )
            .size_full(),
        )
        .into_any_element()
}
