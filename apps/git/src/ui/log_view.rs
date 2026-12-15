use gpui::{
    AnyElement, ClickEvent, Context, HighlightStyle, IntoElement, MouseButton, MouseDownEvent,
    Rgba, SharedString, StyledText, Window, div, list, prelude::*, px,
};
use ui_kit_gpui::columns::{ROW_HEIGHT, empty_note};
use ui_kit_gpui::commit_graph::commit_graph_row;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::scrollbar::scroll_area;
use ui_kit_gpui::table::{
    CellAlign, CellWidth, RowMark, RowShell, header_row, row_shell, text_cell,
};
use ui_kit_gpui::theme::{self, palette, radius, space, text};

use super::format;
use super::log_model::highlight;
use super::row_look;
use super::shell::{Pane, Shell};
use crate::git::record::{LabelKind, RefLabel};

const AUTHOR_WIDTH: f32 = 160.0;
const DATE_WIDTH: f32 = 150.0;
const HASH_WIDTH: f32 = 84.0;
const CELL_PAD: f32 = 8.0;
const PILL_PAD: f32 = 6.0;
const MATCH_FILL: f32 = 0.38;

fn marked(content: &str, range: Option<std::ops::Range<usize>>) -> AnyElement {
    let text = SharedString::from(content.to_string());
    match range {
        Some(r) => {
            let style = HighlightStyle {
                background_color: Some(theme::tint(palette().accent, MATCH_FILL).into()),
                ..Default::default()
            };
            StyledText::new(text)
                .with_highlights([(r, style)])
                .into_any_element()
        }
        None => text.into_any_element(),
    }
}

fn pill(label: &RefLabel) -> impl IntoElement {
    let p = palette();
    let color = match label.kind {
        LabelKind::Head => p.accent,
        LabelKind::Local => p.success,
        LabelKind::Remote => p.line_strong,
        LabelKind::Tag | LabelKind::Other => p.text_dim,
    };
    div()
        .flex_none()
        .px(px(PILL_PAD))
        .rounded(px(radius::MARK))
        .bg(theme::tint(color, theme::fills().graph_fill))
        .text_size(px(text::SMALL))
        .text_color(p.text_strong)
        .child(label.name.clone())
}

fn cell(width: f32, content: impl IntoElement) -> gpui::Div {
    text_cell(CellWidth::Fixed(width), CellAlign::Start, content)
}

fn heading(label: &'static str, width: Option<f32>, color: Rgba) -> gpui::Div {
    let width = width.map_or(CellWidth::Flex { min: 0.0 }, CellWidth::Fixed);
    text_cell(width, CellAlign::Start, label)
        .font_weight(theme::STRONG)
        .text_color(color)
}

impl Shell {
    pub fn log_pane(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let header = header_row()
            .items_center()
            .child(heading("Subject", None, p.text_strong))
            .child(heading("Author", Some(AUTHOR_WIDTH), p.text_strong))
            .child(heading("Date", Some(DATE_WIDTH), p.text_strong))
            .child(heading("Hash", Some(HASH_WIDTH), p.text_strong));
        let empty = (self.log.len() == 0 && !self.log.loading).then(|| {
            let message = if self.log.filtered() {
                "No commits match the filter."
            } else {
                "No commits on this branch yet."
            };
            empty_note(message)
        });
        let rows = list(
            self.log_list.clone(),
            cx.processor(|shell: &mut Shell, i: usize, window, cx| shell.log_row(i, window, cx)),
        )
        .flex_1()
        .min_h_0();
        let content = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .children(empty)
            .child(rows);
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(header)
            .child(scroll_area("log", self.log_list.clone(), content))
    }

    fn log_row(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(i) = self.log.index(row) else {
            return div().into_any_element();
        };
        let focused_row = self.log.selected_row();
        let glide = row_look::highlight(&mut self.chrome.log_glide, focused_row, row, window);
        let p = palette();
        let c = &self.log.commits[i];
        let selected = self.log.selected == Some(i);
        let focused = selected && self.pane == Pane::Log && self.focus.is_focused(window);
        let mark = if selected { " selected" } else { "" };
        let name = format!("log row \"{}\"{mark}", c.subject);
        let q = self.log.query();
        let graph = (!self.log.filtered()).then(|| {
            let g = self.log.graph.row(i).unwrap_or_default();
            commit_graph_row(g, self.log.graph.width())
                .head(self.log.head_index == Some(i))
                .selected(selected)
        });
        let strong = selected.then_some(p.text_strong);
        let short = format::short(&c.hash);
        let hash_match =
            (!q.is_empty() && c.hash.starts_with(q)).then(|| 0..q.len().min(short.len()));
        let subject = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X / 2.0))
            .px(px(CELL_PAD))
            .overflow_hidden()
            .children(c.refs.iter().map(pill))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(strong.unwrap_or(p.text))
                    .child(marked(&c.subject, highlight(&c.subject, q))),
            );
        let dim = strong.unwrap_or(p.text_dim);
        let content = graph
            .map(|g| {
                div()
                    .flex_none()
                    .pl(px(CELL_PAD))
                    .child(g)
                    .into_any_element()
            })
            .into_iter()
            .chain([
                subject.into_any_element(),
                cell(AUTHOR_WIDTH, marked(&c.author, highlight(&c.author, q)))
                    .text_color(dim)
                    .into_any_element(),
                cell(DATE_WIDTH, format::date(c.time))
                    .text_color(dim)
                    .into_any_element(),
                cell(HASH_WIDTH, marked(short, hash_match))
                    .text_size(px(text::MONOSPACE))
                    .text_color(dim)
                    .into_any_element(),
            ]);
        let mark = match (selected, focused) {
            (true, true) => RowMark::Focused,
            (true, false) => RowMark::Selected,
            _ => RowMark::Plain,
        };
        let shell = RowShell {
            height: ROW_HEIGHT,
            group: "log-row",
            mark,
            highlight: glide,
        };
        row_shell(("commit", row), shell, content.collect::<Vec<_>>())
            .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                shell.pane = Pane::Log;
                shell.select_commit(i, cx);
                window.focus(&shell.focus, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |shell, e: &MouseDownEvent, window, cx| {
                    shell.pane = Pane::Log;
                    shell.select_commit(i, cx);
                    window.focus(&shell.focus, cx);
                    shell.open_log_menu(i, e.position, window, cx);
                }),
            )
            .inspect_as(name)
            .into_any_element()
    }
}
