use std::ops::Range;
use std::time::{Duration, Instant};

use gpui::{HighlightStyle, Rgba, SharedString};
use similar::{Algorithm, DiffTag, capture_diff_slices_deadline};

use crate::theme::{SyntaxColors, SyntaxRole, palette, syntax_colors};

pub const TAB_WIDTH: usize = 4;
pub const WORD_DIFF_BUDGET: Duration = Duration::from_millis(5);
pub const MIN_SHARED: f32 = 0.3;
pub const MAX_WORD_DIFF_CHARS: usize = 4_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpanColor {
    Role(SyntaxRole),
    Fixed(Rgba),
}

impl SpanColor {
    pub fn resolve(&self, colors: &SyntaxColors, text: Rgba) -> Rgba {
        match *self {
            SpanColor::Role(role) => colors.color(role, text),
            SpanColor::Fixed(color) => color,
        }
    }
}

impl From<SyntaxRole> for SpanColor {
    fn from(role: SyntaxRole) -> Self {
        SpanColor::Role(role)
    }
}

impl From<Rgba> for SpanColor {
    fn from(color: Rgba) -> Self {
        SpanColor::Fixed(color)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StyleSpan {
    pub range: Range<usize>,
    pub color: SpanColor,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Word,
    Space,
    Other,
}

fn class(c: char) -> Class {
    if c.is_alphanumeric() || c == '_' {
        Class::Word
    } else if c.is_whitespace() {
        Class::Space
    } else {
        Class::Other
    }
}

fn tokens(s: &str) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = Vec::new();
    let mut prev: Option<Class> = None;
    for (i, c) in s.char_indices() {
        let k = class(c);
        let end = i + c.len_utf8();
        match out.last_mut() {
            Some(last) if prev == Some(k) && k != Class::Other => last.end = end,
            _ => out.push(i..end),
        }
        prev = Some(k);
    }
    out
}

pub fn intra(old: &str, new: &str) -> (Vec<Range<usize>>, Vec<Range<usize>>) {
    let too_long =
        |s: &str| s.len() > MAX_WORD_DIFF_CHARS && s.chars().nth(MAX_WORD_DIFF_CHARS).is_some();
    if too_long(old) || too_long(new) {
        return (Vec::new(), Vec::new());
    }
    let (ta, tb) = (tokens(old), tokens(new));
    let a: Vec<&str> = ta.iter().map(|r| &old[r.clone()]).collect();
    let b: Vec<&str> = tb.iter().map(|r| &new[r.clone()]).collect();
    let deadline = Instant::now() + WORD_DIFF_BUDGET;
    let ops = capture_diff_slices_deadline(Algorithm::Myers, &a, &b, Some(deadline));
    let (mut on, mut nn, mut shared) = (Vec::new(), Vec::new(), 0usize);
    let span = |t: &[Range<usize>], r: Range<usize>| {
        (r.start < r.end).then(|| t[r.start].start..t[r.end - 1].end)
    };
    for op in &ops {
        let (tag, o, n) = op.as_tag_tuple();
        if tag == DiffTag::Equal {
            shared += ta[o.clone()].iter().map(|r| r.len()).sum::<usize>();
            continue;
        }
        on.extend(span(&ta, o));
        nn.extend(span(&tb, n));
    }
    let longest = old.trim().len().max(new.trim().len()).max(1);
    if (shared as f32) < MIN_SHARED * longest as f32 {
        return (Vec::new(), Vec::new());
    }
    (on, nn)
}

fn floor_boundary(s: &str, mut i: usize) -> usize {
    i = i.min(s.len());
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

fn expand_tabs(line: &str, mut col: usize) -> (String, Option<Vec<usize>>) {
    if !line.contains('\t') {
        return (line.to_owned(), None);
    }
    let mut out = String::with_capacity(line.len() + 8);
    let mut map = Vec::with_capacity(line.len() + 1);
    for c in line.chars() {
        for _ in 0..c.len_utf8() {
            map.push(out.len());
        }
        if c == '\t' {
            let pad = TAB_WIDTH - col % TAB_WIDTH;
            out.extend(std::iter::repeat_n(' ', pad));
            col += pad;
        } else {
            out.push(c);
            col += 1;
        }
    }
    map.push(out.len());
    (out, Some(map))
}

pub fn columns(line: &str) -> usize {
    line.chars().fold(0, |col, c| {
        if c == '\t' {
            col + TAB_WIDTH - col % TAB_WIDTH
        } else {
            col + 1
        }
    })
}

pub fn window(line: &str, from: usize, count: usize) -> (Range<usize>, usize) {
    let to = from + count;
    let head = &line.as_bytes()[..to.min(line.len())];
    if head.iter().all(|&b| b.is_ascii() && b != b'\t') {
        let start = from.min(head.len());
        return (start..head.len(), start);
    }
    let (mut start, mut col) = (None, 0);
    for (i, c) in line.char_indices() {
        if col >= to {
            let (s, s_col) = start.unwrap_or((i, col));
            return (s..i, s_col);
        }
        let w = if c == '\t' {
            TAB_WIDTH - col % TAB_WIDTH
        } else {
            1
        };
        if start.is_none() && col + w > from {
            start = Some((i, col));
        }
        col += w;
    }
    let (s, s_col) = start.unwrap_or((line.len(), col));
    (s..line.len(), s_col)
}

pub fn styled(
    line: &str,
    bytes: Range<usize>,
    col: usize,
    spans: &[StyleSpan],
    fills: &[(Range<usize>, Rgba)],
) -> (SharedString, Vec<(Range<usize>, HighlightStyle)>) {
    let seg = &line[bytes.clone()];
    let clip = |r: &Range<usize>| {
        let (a, b) = (r.start.max(bytes.start), r.end.min(bytes.end));
        (a < b).then(|| a - bytes.start..b - bytes.start)
    };
    let has_role = spans.iter().any(|s| matches!(s.color, SpanColor::Role(_)));
    let colors = syntax_colors();
    let text = if has_role {
        palette().text
    } else {
        Rgba::default()
    };
    let spans: Vec<(Range<usize>, Rgba)> = spans
        .iter()
        .filter_map(|s| clip(&s.range).map(|r| (r, s.color.resolve(&colors, text))))
        .collect();
    let fills: Vec<(Range<usize>, Rgba)> = fills
        .iter()
        .filter_map(|f| clip(&f.0).map(|r| (r, f.1)))
        .collect();
    let mut cuts = vec![0, seg.len()];
    for r in spans.iter().chain(&fills).map(|s| &s.0) {
        cuts.push(floor_boundary(seg, r.start));
        cuts.push(floor_boundary(seg, r.end));
    }
    cuts.sort_unstable();
    cuts.dedup();
    let (text, map) = expand_tabs(seg, col);
    let at = |i: usize| map.as_ref().map_or(i, |m| m[i]);
    let mut out: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    for w in cuts.windows(2) {
        let (a, b) = (w[0], w[1]);
        if a >= b {
            continue;
        }
        let covers = |r: &Range<usize>| r.start <= a && b <= r.end;
        let color = spans.iter().rev().find(|s| covers(&s.0)).map(|s| s.1);
        let fill = fills.iter().rev().find(|f| covers(&f.0)).map(|f| f.1);
        if color.is_none() && fill.is_none() {
            continue;
        }
        let style = HighlightStyle {
            color: color.map(Into::into),
            background_color: fill.map(Into::into),
            ..Default::default()
        };
        out.push((at(a)..at(b), style));
    }
    (text.into(), out)
}

#[cfg(test)]
#[path = "diff_view_inline_tests.rs"]
mod tests;
