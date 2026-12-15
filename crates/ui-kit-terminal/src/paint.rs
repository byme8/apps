use alacritty_terminal::vte::ansi::CursorShape;
use gpui::{
    BorderStyle, Bounds, Font, FontStyle, Hsla, PaintQuad, Pixels, Point, ShapedLine, SharedString,
    StrikethroughStyle, TextRun, UnderlineStyle, Window, fill, outline, point, px, size,
};
use ui_kit_gpui::theme::{REGULAR, STRONG, palette, text};

use crate::grid::{self, Frame};
use crate::terminal::Layout;

const BAR_WIDTH: f32 = 2.0;

pub(crate) struct Painted {
    pub fills: Vec<PaintQuad>,
    pub lines: Vec<(Point<Pixels>, ShapedLine)>,
    pub cursor: Vec<PaintQuad>,
    pub cursor_text: Option<(Point<Pixels>, ShapedLine)>,
}

fn shape(
    window: &mut Window,
    family: &SharedString,
    text: &str,
    style: &grid::Style,
) -> ShapedLine {
    let font = Font {
        weight: if style.bold { STRONG } else { REGULAR },
        style: if style.italic {
            FontStyle::Italic
        } else {
            FontStyle::Normal
        },
        ..gpui::font(family.clone())
    };
    let color = style.color.into();
    let run = TextRun {
        len: text.len(),
        font,
        color,
        background_color: None,
        underline: style.underline.then_some(UnderlineStyle {
            color: Some(color),
            thickness: px(1.0),
            wavy: false,
        }),
        strikethrough: style.strike.then_some(StrikethroughStyle {
            color: Some(color),
            thickness: px(1.0),
        }),
    };
    window.text_system().shape_line(
        SharedString::from(text.to_string()),
        px(text::MONOSPACE),
        &[run],
        None,
    )
}

pub(crate) fn paint_frame(
    frame: &Frame,
    layout: &Layout,
    focused: bool,
    marked: Option<&str>,
    family: &SharedString,
    window: &mut Window,
) -> Painted {
    let (cw, ch) = (layout.cell_width, layout.cell_height);
    let at = |row: usize, col: usize| layout.origin + point(cw * col as f32, ch * row as f32);
    let mut painted = Painted {
        fills: Vec::new(),
        lines: Vec::new(),
        cursor: Vec::new(),
        cursor_text: None,
    };
    for (r, row) in frame.rows.iter().enumerate() {
        for f in &row.fills {
            painted.fills.push(fill(
                Bounds::new(at(r, f.col), size(cw * f.len as f32, ch)),
                f.color,
            ));
        }
        for b in &row.batches {
            painted
                .lines
                .push((at(r, b.col), shape(window, family, &b.text, &b.style)));
        }
    }
    let Some(c) = frame.cursor.as_ref() else {
        return painted;
    };
    let p = palette();
    let origin = at(c.row, c.col);
    if let Some(text) = marked.filter(|t| !t.is_empty()) {
        let style = grid::Style {
            color: p.text_strong,
            underline: true,
            ..c.style
        };
        let line = shape(window, family, text, &style);
        painted
            .cursor
            .push(fill(Bounds::new(origin, size(line.width, ch)), p.canvas));
        painted.cursor_text = Some((origin, line));
        return painted;
    }
    let cell = Bounds::new(origin, size(cw * c.width as f32, ch));
    let bar = |w: Pixels, h: Pixels, y: Pixels| {
        fill(
            Bounds::new(origin + point(Pixels::ZERO, y), size(w, h)),
            p.text_strong,
        )
    };
    match (c.shape, focused) {
        (CursorShape::Block, true) => {
            painted.cursor.push(fill(cell, p.text_strong));
            let style = grid::Style {
                color: p.canvas,
                ..c.style
            };
            painted.cursor_text = Some((origin, shape(window, family, &c.text, &style)));
        }
        (CursorShape::Beam, _) => painted.cursor.push(bar(px(BAR_WIDTH), ch, Pixels::ZERO)),
        (CursorShape::Underline, _) => {
            painted
                .cursor
                .push(bar(cell.size.width, px(BAR_WIDTH), ch - px(BAR_WIDTH)))
        }
        (CursorShape::Hidden, _) => {}
        _ => painted
            .cursor
            .push(outline(cell, Hsla::from(p.text_strong), BorderStyle::Solid)),
    }
    painted
}
