mod pen;
#[cfg(test)]
mod tests;

use std::io::Write;

use alacritty_terminal::Term;
use alacritty_terminal::grid::{Cursor, Dimensions, Grid};
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::TermMode;
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::vte::ansi::{
    CharsetIndex, CursorShape, CursorStyle, NamedColor, StandardCharset,
};
use pen::Pen;

const SPACERS: Flags = Flags::WIDE_CHAR_SPACER.union(Flags::LEADING_WIDE_CHAR_SPACER);
const CHARSETS: [(CharsetIndex, u8); 4] = [
    (CharsetIndex::G0, b'('),
    (CharsetIndex::G1, b')'),
    (CharsetIndex::G2, b'*'),
    (CharsetIndex::G3, b'+'),
];
const SWITCHED_ON: [(TermMode, &str); 11] = [
    (TermMode::APP_CURSOR, "?1h"),
    (TermMode::ORIGIN, "?6h"),
    (TermMode::MOUSE_REPORT_CLICK, "?1000h"),
    (TermMode::MOUSE_DRAG, "?1002h"),
    (TermMode::MOUSE_MOTION, "?1003h"),
    (TermMode::FOCUS_IN_OUT, "?1004h"),
    (TermMode::UTF8_MOUSE, "?1005h"),
    (TermMode::SGR_MOUSE, "?1006h"),
    (TermMode::BRACKETED_PASTE, "?2004h"),
    (TermMode::INSERT, "4h"),
    (TermMode::LINE_FEED_NEW_LINE, "20h"),
];
const SWITCHED_OFF: [(TermMode, &str); 4] = [
    (TermMode::LINE_WRAP, "?7l"),
    (TermMode::SHOW_CURSOR, "?25l"),
    (TermMode::URGENCY_HINTS, "?1042l"),
    (TermMode::ALTERNATE_SCROLL, "?1007l"),
];

struct Writer {
    out: Vec<u8>,
    pen: Pen,
}

impl Writer {
    fn say(&mut self, sequence: &str) {
        self.out.extend(b"\x1b");
        self.out.extend(sequence.as_bytes());
    }

    fn take(&mut self, pen: Pen) {
        if pen != self.pen {
            pen.put_down(&mut self.out);
            self.pen = pen;
        }
    }

    fn letter(&mut self, letter: char) {
        let mut bytes = [0; 4];
        self.out.extend(letter.encode_utf8(&mut bytes).as_bytes());
    }

    fn cell(&mut self, cell: &Cell) {
        if cell.flags.intersects(SPACERS) {
            return;
        }
        self.take(Pen::of(cell));
        self.letter(if cell.c == '\t' { ' ' } else { cell.c });
        for joined in cell.zerowidth().into_iter().flatten() {
            self.letter(*joined);
        }
    }

    fn lines(&mut self, grid: &Grid<Cell>) {
        let last = grid.bottommost_line();
        let mut line = grid.topmost_line();
        while line <= last {
            for column in 0..used(grid, line) {
                self.cell(&grid[line][Column(column)]);
            }
            if line < last && !goes_on(grid, line) {
                self.take(Pen::default());
                self.out.extend(b"\r\n");
            } else if line < last && used(grid, line + 1) == 0 {
                self.take(Pen::default());
                self.out.extend(b" \r\x1b[K");
            }
            line += 1;
        }
    }

    fn cursor(&mut self, grid: &Grid<Cell>, cursor: &Cursor<Cell>) {
        let Point { line, column } = cursor.point;
        let cell = &grid[line][column];
        let is_second_half = cell.flags.contains(Flags::WIDE_CHAR_SPACER) && column > 0;
        let start = if cursor.input_needs_wrap && is_second_half {
            column - 1
        } else {
            column
        };
        self.say(&format!("[{};{}H", line + 1, start + 1));
        if cursor.input_needs_wrap {
            self.cell(&grid[line][start]);
        }
        self.take(Pen::of(&cursor.template));
        for (index, sign) in CHARSETS {
            let is_drawn =
                cursor.charsets[index] == StandardCharset::SpecialCharacterAndLineDrawing;
            self.out
                .extend([0x1b, sign, if is_drawn { b'0' } else { b'B' }]);
        }
    }

    fn screen(&mut self, grid: &Grid<Cell>, mode: TermMode) {
        self.lines(grid);
        self.cursor(grid, &grid.saved_cursor);
        self.say("7");
        self.modes(mode);
        self.cursor(grid, &grid.cursor);
    }

    fn modes(&mut self, mode: TermMode) {
        for (_, code) in SWITCHED_ON.iter().filter(|(own, _)| mode.contains(*own)) {
            self.say(&format!("[{code}"));
        }
        for (_, code) in SWITCHED_OFF.iter().filter(|(own, _)| !mode.contains(*own)) {
            self.say(&format!("[{code}"));
        }
        if mode.contains(TermMode::APP_KEYPAD) {
            self.say("=");
        }
    }

    fn style(&mut self, CursorStyle { shape, blinking }: CursorStyle) {
        let steady = match shape {
            CursorShape::Underline => 4,
            CursorShape::Beam => 6,
            _ => 2,
        };
        self.say(&format!("[{} q", steady - u8::from(blinking)));
    }
}

fn goes_on(grid: &Grid<Cell>, line: Line) -> bool {
    grid[line][grid.last_column()]
        .flags
        .contains(Flags::WRAPLINE)
}

fn used(grid: &Grid<Cell>, line: Line) -> usize {
    if goes_on(grid, line) {
        return grid.columns();
    }
    let last = grid[line][..].iter().rposition(|cell| {
        let is_blank = matches!(cell.c, ' ' | '\t') && cell.zerowidth().is_none();
        !is_blank || Pen::of(cell).is_seen_on_nothing()
    });
    last.map_or(0, |at| at + 1)
}

fn colors<T>(term: &Term<T>, out: &mut Vec<u8>) {
    let dynamic = [
        (NamedColor::Foreground, 10),
        (NamedColor::Background, 11),
        (NamedColor::Cursor, 12),
    ];
    let named = dynamic.map(|(name, code)| (name as usize, format!("{code}")));
    let indexed = (0..256).map(|index| (index, format!("4;{index}")));
    for (index, code) in indexed.chain(named) {
        if let Some(color) = term.colors()[index] {
            let _ = write!(out, "\x1b]{code};{color}\x1b\\");
        }
    }
}

pub fn of<T>(term: &mut Term<T>) -> Vec<u8> {
    let mut writer = Writer {
        out: Vec::new(),
        pen: Pen::default(),
    };
    colors(term, &mut writer.out);
    let mode = *term.mode();
    if mode.contains(TermMode::ALT_SCREEN) {
        let shown = term.grid().clone();
        term.swap_alt();
        writer.screen(term.grid(), TermMode::default());
        term.swap_alt();
        *term.grid_mut() = shown;
        writer.say("[?1049h");
        writer.say("[H");
    }
    writer.screen(term.grid(), mode);
    if term.cursor_style() != CursorStyle::default() {
        writer.style(term.cursor_style());
    }
    writer.out
}
