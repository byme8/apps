use std::cell::OnceCell;
use std::ops::Range;

use gpui::{SharedString, StyledText};

use super::{Lang, LineSpans, highlight};
use crate::diff_view::StyleSpan;
use crate::syntax::{SyntaxRole, role_styles};

pub const MAX_BYTES: usize = 100 * 1024;
pub const MAX_LINE_CHARS: usize = 10_000;

pub type TextSpans = Vec<(Range<usize>, SyntaxRole)>;

pub fn is_too_long(text: &str) -> bool {
    let is_long =
        |line: &str| line.len() > MAX_LINE_CHARS && line.chars().nth(MAX_LINE_CHARS).is_some();
    text.len() > MAX_BYTES || text.lines().any(is_long)
}

pub fn highlight_text(lang: Lang, text: &str) -> TextSpans {
    if is_too_long(text) {
        return Vec::new();
    }
    let mut start = 0;
    let mut spans = Vec::new();
    for (line, found) in text.split_inclusive('\n').zip(highlight(lang, text)) {
        spans.extend(
            found
                .into_iter()
                .map(|(range, role)| (start + range.start..start + range.end, role)),
        );
        start += line.len();
    }
    spans
}

pub fn highlight_lines(lang: Lang, text: &str) -> Vec<Vec<StyleSpan>> {
    if is_too_long(text) {
        return Vec::new();
    }
    spans(&highlight(lang, text))
}

pub fn spans(lines: &[LineSpans]) -> Vec<Vec<StyleSpan>> {
    lines
        .iter()
        .map(|line| {
            line.iter()
                .map(|(range, role)| StyleSpan {
                    range: range.clone(),
                    color: (*role).into(),
                })
                .collect()
        })
        .collect()
}

pub struct HighlightedText {
    text: SharedString,
    lang: Option<Lang>,
    spans: OnceCell<TextSpans>,
}

impl HighlightedText {
    pub fn new(text: impl Into<SharedString>, lang: Option<Lang>) -> Self {
        Self {
            text: text.into(),
            lang,
            spans: OnceCell::new(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn styled(&self) -> StyledText {
        let spans = self.spans.get_or_init(|| {
            self.lang
                .map(|lang| highlight_text(lang, &self.text))
                .unwrap_or_default()
        });
        StyledText::new(self.text.clone()).with_highlights(role_styles(spans))
    }
}
