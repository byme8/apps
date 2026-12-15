use alacritty_terminal::Term;
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::point_to_viewport;
use alacritty_terminal::vte::ansi::CursorShape;
use gpui::Rgba;
use ui_kit_gpui::theme::palette;

use crate::colors;
use crate::pty::Listener;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Style {
    pub color: Rgba,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
}

pub(crate) struct Batch {
    pub col: usize,
    pub end: usize,
    pub text: String,
    pub style: Style,
    joinable: bool,
}

pub(crate) struct Fill {
    pub col: usize,
    pub len: usize,
    pub color: Rgba,
}

#[derive(Default)]
pub(crate) struct Row {
    pub batches: Vec<Batch>,
    pub fills: Vec<Fill>,
}

pub(crate) struct Cursor {
    pub row: usize,
    pub col: usize,
    pub width: usize,
    pub shape: CursorShape,
    pub text: String,
    pub style: Style,
}

pub(crate) struct Frame {
    pub rows: Vec<Row>,
    pub cursor: Option<Cursor>,
}

impl Row {
    fn fill(&mut self, col: usize, len: usize, color: Rgba) {
        if let Some(last) = self.fills.last_mut()
            && last.col + last.len == col
            && last.color == color
        {
            last.len += len;
            return;
        }
        self.fills.push(Fill { col, len, color });
    }

    fn text(&mut self, col: usize, width: usize, text: &str, style: Style) {
        let simple = width == 1 && text.is_ascii();
        if let Some(last) = self.batches.last_mut()
            && simple
            && last.joinable
            && last.end == col
            && last.style == style
        {
            last.text.push_str(text);
            last.end += 1;
            return;
        }
        if text == " " && !style.underline && !style.strike {
            return;
        }
        self.batches.push(Batch {
            col,
            end: col + width,
            text: text.to_string(),
            style,
            joinable: simple,
        });
    }
}

pub(crate) fn frame(term: &Term<Listener>, rows: usize) -> Frame {
    let content = term.renderable_content();
    let offset = content.display_offset;
    let mut out: Vec<Row> = (0..rows).map(|_| Row::default()).collect();
    let mut cursor_style = None;
    for indexed in content.display_iter {
        let Some(at) = point_to_viewport(offset, indexed.point) else {
            continue;
        };
        let Some(row) = out.get_mut(at.line) else {
            continue;
        };
        let cell = indexed.cell;
        if cell
            .flags
            .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
        {
            continue;
        }
        let col = at.column.0;
        let width = if cell.flags.contains(Flags::WIDE_CHAR) {
            2
        } else {
            1
        };
        let mut fg = colors::foreground(cell.fg, cell.flags, content.colors);
        let mut bg = colors::background(cell.bg, content.colors);
        if cell.flags.contains(Flags::INVERSE) {
            (fg, bg) = (bg.unwrap_or(palette().canvas), Some(fg));
        }
        if content.selection.is_some_and(|s| s.contains(indexed.point)) {
            bg = Some(palette().select);
        }
        if let Some(color) = bg {
            row.fill(col, width, color);
        }
        let style = Style {
            color: fg,
            bold: cell.flags.contains(Flags::BOLD),
            italic: cell.flags.contains(Flags::ITALIC),
            underline: cell.flags.intersects(Flags::ALL_UNDERLINES),
            strike: cell.flags.contains(Flags::STRIKEOUT),
        };
        let mut text = if cell.flags.contains(Flags::HIDDEN) {
            ' '.to_string()
        } else {
            cell.c.to_string()
        };
        text.extend(cell.zerowidth().into_iter().flatten());
        if indexed.point == content.cursor.point {
            cursor_style = Some((text.clone(), style, width));
        }
        row.text(col, width, &text, style);
    }
    let cursor = point_to_viewport(offset, content.cursor.point)
        .filter(|at| at.line < rows && content.cursor.shape != CursorShape::Hidden)
        .map(|at| {
            let (text, style, width) = cursor_style.unwrap_or_else(|| {
                (
                    " ".into(),
                    Style {
                        color: palette().text,
                        bold: false,
                        italic: false,
                        underline: false,
                        strike: false,
                    },
                    1,
                )
            });
            Cursor {
                row: at.line,
                col: at.column.0,
                width,
                shape: content.cursor.shape,
                text,
                style,
            }
        });
    Frame { rows: out, cursor }
}
