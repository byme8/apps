use std::ops::Range;

use gpui::{AnyElement, App, MouseButton, div, prelude::*, px};
use ui_kit_gpui::code_excerpt::code_excerpt;
use ui_kit_gpui::dialog::panel;
use ui_kit_gpui::filter_list::PANEL_PAD;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::{self, palette, space};

use super::diff_load::spans;
use super::diff_pane::FileDiffPane;
use super::lsp_preview::FileText;
use crate::lsp::Location;

const CONTEXT_LINES: usize = 10;
const PREVIEW_WIDTH: f32 = 680.0;

fn symbol_at(line: &str, at: usize) -> Option<Range<usize>> {
    if at > line.len() || !line.is_char_boundary(at) {
        return None;
    }
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let start = line[..at]
        .char_indices()
        .rev()
        .take_while(|(_, c)| word(*c))
        .last()
        .map_or(at, |(i, _)| i);
    let end = line[at..]
        .char_indices()
        .find(|(_, c)| !word(*c))
        .map_or(line.len(), |(i, _)| at + i);
    (start < end).then_some(start..end)
}

pub fn note(message: &'static str) -> AnyElement {
    div()
        .text_color(palette().text_dim)
        .child(message)
        .into_any_element()
}

pub fn file_excerpt(
    f: &FileText,
    start: usize,
    end: usize,
    target: Option<(usize, usize)>,
    cx: &App,
) -> AnyElement {
    let end = end.min(f.lines.len());
    if start >= end {
        return note("This line is no longer in the file.");
    }
    let colored = f.roles.len();
    let styles = spans(&f.roles[start.min(colored)..end.min(colored)]);
    let emphasis = target.and_then(|(line, offset)| {
        let text = f.lines.get(line)?;
        symbol_at(text, offset)
    });
    code_excerpt(
        &f.lines[start..end],
        start + 1,
        target.map(|(line, _)| line + 1),
        emphasis,
        &styles,
        cx,
    )
}

fn excerpt(f: &FileText, loc: &Location, cx: &App) -> AnyElement {
    let target = loc.line as usize;
    let start = target.saturating_sub(CONTEXT_LINES);
    let end = target + CONTEXT_LINES + 1;
    file_excerpt(f, start, end, Some((target, loc.offset)), cx)
}

impl FileDiffPane {
    pub(super) fn lsp_preview_panel(&self, cx: &App) -> Option<AnyElement> {
        let r = self.lsp.results.as_ref()?;
        let at = r.preview.at?;
        let loc = r.found.get(at)?;
        let path = r.paths.get(at)?;
        let body = match r.preview.cache.get(&loc.path) {
            None => note("Loading…"),
            Some(f) if f.lines.is_empty() => note("This file could not be read."),
            Some(f) => excerpt(f, loc, cx),
        };
        let p = palette();
        Some(
            panel()
                .flex_shrink(1.0)
                .min_w_0()
                .w(px(PREVIEW_WIDTH))
                .p(px(PANEL_PAD))
                .gap(px(PANEL_PAD))
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .px(px(space::ITEM_X))
                        .pb(px(PANEL_PAD))
                        .border_b(px(theme::stroke::HAIRLINE))
                        .border_color(p.line)
                        .truncate()
                        .font_weight(theme::STRONG)
                        .text_color(p.text_strong)
                        .child(format!("{path}:{}", loc.line + 1)),
                )
                .child(body)
                .inspect_as("lsp preview")
                .into_any_element(),
        )
    }
}
