use alacritty_terminal::Term;
use alacritty_terminal::event::VoidListener;
use alacritty_terminal::grid::{Dimensions, Grid};
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::{Config, TermMode};
use alacritty_terminal::vte::ansi::Processor;

use super::of;
use super::pen::Pen;
use crate::terminal::pty::Size;

const SIZE: Size = Size { cols: 20, rows: 6 };

fn reads(bytes: &[u8]) -> Term<VoidListener> {
    let mut term = Term::new(Config::default(), &SIZE, VoidListener);
    Processor::<alacritty_terminal::vte::ansi::StdSyncHandler>::new().advance(&mut term, bytes);
    term
}

type Seen = (char, Vec<char>, Pen, Flags);

fn seen(cell: &Cell) -> Seen {
    let letter = if cell.c == '\t' { ' ' } else { cell.c };
    let joined = cell.zerowidth().unwrap_or_default().to_vec();
    let is_blank = letter == ' ' && joined.is_empty() && !Pen::of(cell).is_seen_on_nothing();
    let pen = if is_blank {
        Pen::default()
    } else {
        Pen::of(cell)
    };
    (
        letter,
        joined,
        pen,
        cell.flags & (super::SPACERS | Flags::WIDE_CHAR | Flags::WRAPLINE),
    )
}

fn assert_same(one: &Grid<Cell>, other: &Grid<Cell>) {
    assert_eq!(one.history_size(), other.history_size());
    for line in one.topmost_line().0..=one.bottommost_line().0 {
        for column in 0..one.columns() {
            let at = |grid: &Grid<Cell>| seen(&grid[Line(line)][Column(column)]);
            assert!(at(one) == at(other), "line {line}, column {column}");
        }
    }
    let place = |grid: &Grid<Cell>| {
        [&grid.cursor, &grid.saved_cursor]
            .map(|cursor| (cursor.point, cursor.input_needs_wrap, cursor.charsets))
    };
    assert_eq!(place(one), place(other));
    assert!(Pen::of(&one.cursor.template) == Pen::of(&other.cursor.template));
}

fn comes_back(bytes: &str) -> (Term<VoidListener>, Term<VoidListener>) {
    let mut first = reads(bytes.as_bytes());
    let written = of(&mut first);
    let second = reads(&written);
    assert_eq!(first.mode(), second.mode(), "{bytes:?}");
    assert_same(first.grid(), second.grid());
    assert!(first.cursor_style() == second.cursor_style());
    for index in 0..259 {
        assert_eq!(first.colors()[index], second.colors()[index]);
    }
    (first, second)
}

#[test]
fn lines_styles_and_colours_come_back() {
    comes_back("");
    comes_back("one\r\ntwo  \r\n\r\nfour\ttab");
    comes_back("\x1b[1;31mred\x1b[0m \x1b[4:3;58;5;9mwave\x1b[0m \x1b[38;2;1;2;3;48;5;200mall");
    comes_back("\x1b[2;3;7;8;9mstyles\x1b[22m less\x1b[97;104mbright");
    comes_back("\x1b[44mblue to the end\x1b[K\r\nand on\x1b[0m");
    comes_back("e\u{301} \u{1f642} \u{4e00}\u{4e8c}");
}

#[test]
fn ten_thousand_lines_come_back_with_their_wrapping() {
    let long = "a line that is longer than the screen is wide ";
    let lines: String = (0..12_000)
        .map(|line| format!("\x1b[3{}m{line}\x1b[0m {long}\u{4e00}\r\n", line % 8))
        .collect();
    let (first, _) = comes_back(&lines);
    assert_eq!(first.grid().history_size(), 10_000);
}

#[test]
fn a_line_that_goes_on_into_nothing_comes_back() {
    comes_back("12345678901234567890x\r\x1b[K\r\nnext");
    comes_back("1234567890123456789\u{4e00}\r\nnext");
    comes_back("12345678901234567890");
    comes_back("123456789012345678\u{4e00}");
}

#[test]
fn modes_the_cursor_and_what_was_saved_come_back() {
    comes_back("text\x1b[?1h\x1b=\x1b[?2004h\x1b[?1004h\x1b[?25l\x1b[4 q");
    comes_back("text\x1b[?7l\x1b[4h\x1b[20h\x1b[?6h\x1b[3;4H");
    comes_back("\x1b[?1002h\x1b[?1006h\x1b[?1007l\x1b[5 q");
    comes_back("one\x1b[33m\x1b7\x1b[0m\r\ntwo\x1b(0qq");
    comes_back("\x1b]4;3;rgb:11/22/33\x07\x1b]11;#445566\x07text");
}

#[test]
fn the_screen_under_a_full_screen_program_comes_back() {
    let under: String = (0..40).map(|line| format!("under {line}\r\n")).collect();
    let bytes = format!("{under}$ vim\x1b[?1049h\x1b[2J\x1b[2;3Hfile\x1b[32m\x1b[5;1Hstatus");
    let (mut first, mut second) = comes_back(&bytes);
    assert!(first.mode().contains(TermMode::ALT_SCREEN));

    first.swap_alt();
    second.swap_alt();
    assert_same(first.grid(), second.grid());
    assert_eq!(first.grid().history_size(), 35);
}

#[test]
fn taking_the_content_changes_nothing() {
    let mut term = reads(b"$ vim\x1b[?1049h\x1b[?1h\x1b[3;3Hfile");
    let once = of(&mut term);
    assert!(once == of(&mut term));
}
