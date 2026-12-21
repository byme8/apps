use gpui::{AnyElement, Div, canvas, div, prelude::*, px, relative};

use crate::icons::paint_tick;
use crate::markdown::{Align, Block, Inline, Item};
use crate::markdown_view::Paint;
use crate::theme::{self, palette, radius, space, stroke, text};

pub const HEADING_SIZES: [f32; 6] = [
    text::SCREEN_TITLE,
    text::HEADING,
    text::SECTION,
    text::BODY,
    text::BODY,
    text::SMALL,
];
pub const HEADING_LINE: f32 = 1.25;
pub const MARKER_WIDTH: f32 = 22.0;
pub const TASK_BOX: f32 = 14.0;

impl Paint {
    pub(crate) fn block(&mut self, block: &Block) -> AnyElement {
        match block {
            Block::Heading { level, text } => self.heading(*level, text),
            Block::Paragraph(spans) => self.inline(spans, theme::REGULAR),
            Block::List { start, items } => self.list(*start, items),
            Block::Quote(blocks) => self.quote(blocks),
            Block::Code(code) => self.code(code),
            Block::Table { align, head, rows } => self.table(align, head, rows),
            Block::Rule => div()
                .w_full()
                .h(px(stroke::HAIRLINE))
                .my(px(space::ITEM_Y))
                .bg(palette().line)
                .into_any_element(),
        }
    }

    fn stack(&mut self, blocks: &[Block], gap: f32) -> Div {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(gap))
            .children(blocks.iter().map(|b| self.block(b)))
    }

    fn heading(&mut self, level: u8, spans: &Inline) -> AnyElement {
        let p = palette();
        let at = usize::from(level.clamp(1, 6)) - 1;
        let color = if level == 6 {
            p.text_dim
        } else {
            p.text_strong
        };
        div()
            .w_full()
            .when(at > 0, |d| d.mt(px(space::ITEM_Y)))
            .text_size(px(HEADING_SIZES[at]))
            .line_height(relative(HEADING_LINE))
            .when(level <= 2, |d| {
                d.pb(px(space::ITEM_Y)).border_b_1().border_color(p.line)
            })
            .child(self.inline_colored(spans, color, theme::STRONG))
            .into_any_element()
    }

    fn list(&mut self, start: Option<u64>, items: &[Item]) -> AnyElement {
        self.depth += 1;
        let rows: Vec<AnyElement> = items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let marker = match (item.task, start) {
                    (Some(done), _) => task_box(done),
                    (None, Some(first)) => marker_text(format!("{}.", first + i as u64)),
                    (None, None) => marker_text(
                        if self.depth > 1 {
                            "\u{25E6}"
                        } else {
                            "\u{2022}"
                        }
                        .into(),
                    ),
                };
                div()
                    .w_full()
                    .flex()
                    .gap(px(space::ITEM_X / 2.0))
                    .child(
                        div()
                            .flex_none()
                            .w(px(MARKER_WIDTH))
                            .flex()
                            .justify_end()
                            .child(marker),
                    )
                    .child(self.stack(&item.blocks, space::ITEM_Y))
                    .into_any_element()
            })
            .collect();
        self.depth -= 1;
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_Y / 2.0))
            .children(rows)
            .into_any_element()
    }

    fn quote(&mut self, blocks: &[Block]) -> AnyElement {
        let p = palette();
        let outer = self.color;
        self.color = p.text_dim;
        let inner = self.stack(blocks, space::INSET_PAD);
        self.color = outer;
        div()
            .w_full()
            .flex()
            .border_l_2()
            .border_color(p.line_strong)
            .pl(px(space::INSET_PAD))
            .child(inner)
            .into_any_element()
    }

    fn code(&mut self, code: &str) -> AnyElement {
        let p = palette();
        div()
            .id(self.id("markdown-code"))
            .w_full()
            .flex()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .px(px(space::INSET_PAD))
            .py(px(space::INSET_PAD_Y))
            .rounded(px(radius::ROW))
            .bg(p.raised)
            .font_family(self.mono.clone())
            .text_size(px(text::MONOSPACE))
            .text_color(p.text)
            .whitespace_nowrap()
            .child(div().flex_none().children(self.plain(code)))
            .into_any_element()
    }

    fn table(&mut self, align: &[Align], head: &[Inline], rows: &[Vec<Inline>]) -> AnyElement {
        let p = palette();
        let columns = table_columns(align, head);
        let mut row = |cells: &[Inline], header: bool, first: bool| {
            div()
                .w_full()
                .flex()
                .when(header, |d| d.bg(p.panel))
                .when(!first, |d| d.border_t_1().border_color(p.line))
                .children((0..columns).map(|c| {
                    let content = cells.get(c).map(|spans| {
                        let weight = if header {
                            theme::STRONG
                        } else {
                            theme::REGULAR
                        };
                        self.inline(spans, weight)
                    });
                    let cell = div()
                        .flex_1()
                        .min_w_0()
                        .px(px(space::ITEM_X))
                        .py(px(space::ITEM_Y))
                        .when(c > 0, |d| d.border_l_1().border_color(p.line))
                        .children(content);
                    match align.get(c) {
                        Some(Align::Center) => cell.text_center(),
                        Some(Align::Right) => cell.text_right(),
                        _ => cell,
                    }
                }))
                .into_any_element()
        };
        let mut out = vec![row(head, true, true)];
        out.extend(rows.iter().map(|cells| row(cells, false, false)));
        div()
            .w_full()
            .flex()
            .flex_col()
            .border_1()
            .border_color(p.line)
            .rounded(px(radius::ROW))
            .overflow_hidden()
            .children(out)
            .into_any_element()
    }
}

pub(crate) fn table_columns(align: &[Align], head: &[Inline]) -> usize {
    align.len().max(head.len()).max(1)
}

fn marker_text(marker: String) -> AnyElement {
    div()
        .text_color(palette().text_dim)
        .child(marker)
        .into_any_element()
}

fn task_box(done: bool) -> AnyElement {
    let p = palette();
    div()
        .flex_none()
        .mt(px((text::LINE_BODY - TASK_BOX) / 2.0))
        .size(px(TASK_BOX))
        .rounded(px(radius::MARK))
        .border_1()
        .border_color(if done { p.primary } else { p.control_line })
        .bg(if done { p.primary } else { p.control })
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    if done {
                        paint_tick(window, bounds.center(), palette().on_fill);
                    }
                },
            )
            .size_full(),
        )
        .into_any_element()
}
