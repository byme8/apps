use std::ops::Range;

use gpui::{
    App, CursorStyle, Div, ElementId, MouseButton, Rgba, Stateful, StyledText, Window, div,
    prelude::*, px,
};

use crate::code_excerpt::TARGET_FILL;
use crate::diff_view_goto::link_underline;
use crate::diff_view_inline::{StyleSpan, columns, styled, window};
use crate::diff_view_model::DiffMode;
use crate::diff_view_wrap::Segment;
use crate::theme::{self, ModeKind, palette, text};

pub const ROW_HEIGHT: f32 = text::LINE_BODY;
pub const GUTTER_PAD: f32 = 8.0;
pub const MARKER_WIDTH: f32 = 16.0;
pub const TEXT_PAD: f32 = 4.0;
pub const DIVIDER: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiffFills {
    pub line: f32,
    pub word: f32,
    pub filler: f32,
    pub hit: f32,
    pub hit_current: f32,
    pub fold: f32,
}

impl DiffFills {
    pub const DARK: DiffFills = DiffFills {
        line: 0.13,
        word: 0.22,
        filler: 0.28,
        hit: 0.30,
        hit_current: 0.70,
        fold: 0.6,
    };
    pub const LIGHT: DiffFills = DiffFills {
        line: 0.10,
        word: 0.18,
        filler: 0.35,
        hit: 0.24,
        hit_current: 0.55,
        fold: 0.6,
    };

    pub fn active() -> DiffFills {
        match theme::mode() {
            ModeKind::Dark => Self::DARK,
            ModeKind::Light => Self::LIGHT,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Context,
    Removed,
    Added,
    Filler,
}

pub(crate) struct Cell<'a> {
    pub number: Option<u32>,
    pub text: &'a str,
    pub kind: Kind,
    pub spans: &'a [StyleSpan],
    pub fills: Vec<(Range<usize>, Rgba)>,
    pub part: Option<Segment>,
    pub caret: Option<usize>,
    pub link: Option<Range<usize>>,
    pub target: bool,
}

impl Cell<'_> {
    pub fn filler() -> Cell<'static> {
        let (spans, fills) = (&[], Vec::new());
        let (part, caret, link, target) = (None, None, None, false);
        Cell {
            number: None,
            text: "",
            kind: Kind::Filler,
            spans,
            fills,
            part,
            caret,
            link,
            target,
        }
    }

    fn caret_x(&self, paint: Paint) -> Option<f32> {
        let at = self.caret.filter(|_| paint.focused)?;
        let cw = paint.char_width.max(1.0);
        let col = columns(&self.text[..at]) as f32;
        match &self.part {
            Some((bytes, start)) => {
                let inside = bytes.start <= at && (at < bytes.end || bytes.end == self.text.len());
                inside.then_some(TEXT_PAD + (col - *start as f32) * cw)
            }
            None => Some(TEXT_PAD - paint.scroll_x + col * cw),
        }
    }
}

pub const CARET_WIDTH: f32 = 2.0;

#[derive(Clone, Copy)]
pub(crate) struct Paint {
    pub mode: DiffMode,
    pub scroll_x: f32,
    pub gutter: f32,
    pub char_width: f32,
    pub columns: usize,
    pub single: bool,
    pub focused: bool,
}

pub(crate) fn hue(kind: Kind) -> Option<Rgba> {
    let p = palette();
    match kind {
        Kind::Removed => Some(p.danger),
        Kind::Added => Some(p.success),
        Kind::Context | Kind::Filler => None,
    }
}

fn line_fill(kind: Kind) -> Option<Rgba> {
    let f = DiffFills::active();
    match kind {
        Kind::Filler => Some(theme::tint(palette().line, f.filler)),
        k => hue(k).map(|c| theme::tint(c, f.line)),
    }
}

pub(crate) fn word_fill(kind: Kind) -> Option<Rgba> {
    hue(kind).map(|c| theme::tint(c, DiffFills::active().word))
}

fn gutter(number: Option<u32>, width: f32) -> Div {
    div()
        .flex_none()
        .w(px(width))
        .h_full()
        .pr(px(GUTTER_PAD))
        .flex()
        .justify_end()
        .text_color(palette().text_dim)
        .when_some(number, |d, n| d.child((n + 1).to_string()))
}

fn marker(kind: Kind, lead: bool) -> Div {
    let glyph = match kind {
        Kind::Removed if lead => "-",
        Kind::Added if lead => "+",
        _ => "",
    };
    div()
        .flex_none()
        .w(px(MARKER_WIDTH))
        .h_full()
        .flex()
        .justify_center()
        .when_some(hue(kind), |d, c| d.text_color(c))
        .child(glyph)
}

fn text_area(cell: &Cell, paint: Paint) -> Div {
    let pointer = if cell.link.is_some() {
        CursorStyle::PointingHand
    } else {
        CursorStyle::IBeam
    };
    let area = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_hidden()
        .relative()
        .cursor(pointer);
    if cell.kind == Kind::Filler {
        return area;
    }
    let cw = paint.char_width.max(1.0);
    let (bytes, col, left) = match &cell.part {
        Some((bytes, col)) => (bytes.clone(), *col, TEXT_PAD),
        None => {
            let first = ((paint.scroll_x - TEXT_PAD) / cw).floor().max(0.0) as usize;
            let (bytes, col) = window(cell.text, first, paint.columns);
            (bytes, col, TEXT_PAD - paint.scroll_x + col as f32 * cw)
        }
    };
    let (content, highlights) = styled(cell.text, bytes, col, cell.spans, &cell.fills);
    let caret = cell.caret_x(paint).map(|x| {
        div()
            .absolute()
            .top_0()
            .left(px(x))
            .w(px(CARET_WIDTH))
            .h_full()
            .bg(palette().text_strong)
    });
    area.children(caret)
        .children(link_underline(cell, paint))
        .child(
            div()
                .absolute()
                .top_0()
                .left(px(left))
                .h_full()
                .whitespace_nowrap()
                .text_color(palette().text)
                .child(StyledText::new(content).with_highlights(highlights)),
        )
}

fn target_tint() -> Div {
    div()
        .absolute()
        .inset_0()
        .bg(theme::tint(palette().accent, TARGET_FILL))
}

fn half(cell: &Cell, paint: Paint) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .relative()
        .when_some(line_fill(cell.kind), |d, c| d.bg(c))
        .when(cell.target, |d| d.child(target_tint()))
        .child(gutter(cell.number, paint.gutter))
        .child(marker(cell.kind, cell.number.is_some()))
        .child(text_area(cell, paint))
}

fn frame() -> Div {
    div()
        .flex_none()
        .flex()
        .w_full()
        .h(px(ROW_HEIGHT))
        .line_height(px(ROW_HEIGHT))
}

pub(crate) fn side_by_side(old: Cell, new: Cell, paint: Paint) -> Div {
    frame()
        .child(half(&old, paint))
        .child(div().flex_none().w(px(DIVIDER)).h_full().bg(palette().line))
        .child(half(&new, paint))
}

pub(crate) fn unified(old_number: Option<u32>, cell: Cell, paint: Paint) -> Div {
    frame()
        .relative()
        .when_some(line_fill(cell.kind), |d, c| d.bg(c))
        .when(cell.target, |d| d.child(target_tint()))
        .when(!paint.single, |d| d.child(gutter(old_number, paint.gutter)))
        .child(gutter(cell.number, paint.gutter))
        .child(marker(cell.kind, cell.number.is_some()))
        .child(text_area(&cell, paint))
}

pub(crate) fn fold_row(
    id: impl Into<ElementId>,
    hidden: u32,
    on_expand: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let p = palette();
    let label = if hidden == 1 {
        "Show 1 unchanged line".to_owned()
    } else {
        format!("Show {hidden} unchanged lines")
    };
    frame()
        .id(id)
        .items_center()
        .pl(px(GUTTER_PAD))
        .bg(theme::tint(p.panel, DiffFills::active().fold))
        .border_y_1()
        .border_color(p.line)
        .text_color(p.text_dim)
        .cursor_pointer()
        .hover(move |s| s.bg(p.control_hover).text_color(p.text_strong))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            on_expand(window, cx)
        })
        .child(label)
}
