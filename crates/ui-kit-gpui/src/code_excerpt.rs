use std::ops::Range;

use gpui::{AnyElement, App, HighlightStyle, StyledText, combine_highlights, div, prelude::*, px};

use crate::diff_view::{StyleSpan, mono_family};
use crate::theme::{self, palette, space, text, tint};

pub const LINE_CHARS_MAX: usize = 240;
pub const TARGET_FILL: f32 = 0.14;
pub const EMPHASIS_FILL: f32 = 0.35;
pub const GUTTER_CHAR_WIDTH: f32 = 0.6;

struct Row<'a> {
    line: &'a str,
    number: usize,
    target: bool,
    emphasis: Option<Range<usize>>,
    spans: &'a [StyleSpan],
    digits: usize,
}

fn row(r: Row) -> AnyElement {
    let p = palette();
    let cut = r
        .line
        .char_indices()
        .nth(LINE_CHARS_MAX)
        .map_or(r.line.len(), |(at, _)| at);
    let shown = r.line[..cut].replace('\t', " ");
    let syntax = theme::syntax_colors();
    let colors = r.spans.iter().filter_map(|s| {
        let range = s.range.start.min(cut)..s.range.end.min(cut);
        let style = HighlightStyle {
            color: Some(s.color.resolve(&syntax, p.text).into()),
            ..HighlightStyle::default()
        };
        (!range.is_empty()).then_some((range, style))
    });
    let emphasis = r
        .emphasis
        .map(|e| e.start.min(cut)..e.end.min(cut))
        .filter(|e| !e.is_empty())
        .map(|e| {
            let style = HighlightStyle {
                font_weight: Some(theme::STRONG),
                background_color: Some(tint(p.accent, EMPHASIS_FILL).into()),
                ..HighlightStyle::default()
            };
            (e, style)
        });
    let highlights: Vec<_> = combine_highlights(colors, emphasis).collect();
    div()
        .flex()
        .items_center()
        .h(px(text::LINE_BODY))
        .rounded(px(theme::radius::MARK))
        .when(r.target, |d| d.bg(tint(p.accent, TARGET_FILL)))
        .child(
            div()
                .flex_none()
                .w(px((r.digits as f32 + 1.0)
                    * text::MONOSPACE
                    * GUTTER_CHAR_WIDTH))
                .mr(px(space::ITEM_X))
                .text_right()
                .text_color(if r.target { p.text } else { p.text_dim })
                .child(r.number.to_string()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_color(p.text)
                .child(StyledText::new(shown).with_highlights(highlights)),
        )
        .into_any_element()
}

pub fn code_excerpt(
    lines: &[String],
    first_line_number: usize,
    target_line: Option<usize>,
    emphasis_range: Option<Range<usize>>,
    spans: &[Vec<StyleSpan>],
    cx: &App,
) -> AnyElement {
    let last = first_line_number + lines.len().saturating_sub(1);
    let digits = last.to_string().len();
    div()
        .flex()
        .flex_col()
        .font_family(mono_family(cx))
        .text_size(px(text::MONOSPACE))
        .children(lines.iter().enumerate().map(|(i, line)| {
            let number = first_line_number + i;
            let target = target_line == Some(number);
            row(Row {
                line,
                number,
                target,
                emphasis: emphasis_range.clone().filter(|_| target),
                spans: spans.get(i).map_or(&[], Vec::as_slice),
                digits,
            })
        }))
        .into_any_element()
}
