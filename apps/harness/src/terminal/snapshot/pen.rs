use std::io::Write;

use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::vte::ansi::{Color, NamedColor};

const STYLES: [(Flags, &str); 11] = [
    (Flags::BOLD, "1"),
    (Flags::DIM, "2"),
    (Flags::ITALIC, "3"),
    (Flags::UNDERLINE, "4"),
    (Flags::DOUBLE_UNDERLINE, "4:2"),
    (Flags::UNDERCURL, "4:3"),
    (Flags::DOTTED_UNDERLINE, "4:4"),
    (Flags::DASHED_UNDERLINE, "4:5"),
    (Flags::INVERSE, "7"),
    (Flags::HIDDEN, "8"),
    (Flags::STRIKEOUT, "9"),
];

#[derive(Clone, Copy)]
enum Place {
    Letters,
    Behind,
    Under,
}

#[derive(Clone, PartialEq)]
pub struct Pen {
    letters: Color,
    behind: Color,
    under: Option<Color>,
    flags: Flags,
}

impl Default for Pen {
    fn default() -> Self {
        Self::of(&Cell::default())
    }
}

fn add_color(out: &mut Vec<u8>, place: Place, color: Color) {
    let (basic, bright, wide) = match place {
        Place::Letters => (30, 90, 38),
        Place::Behind => (40, 100, 48),
        Place::Under => (0, 0, 58),
    };
    let _ = match color {
        Color::Spec(rgb) => write!(out, ";{wide};2;{};{};{}", rgb.r, rgb.g, rgb.b),
        Color::Indexed(index) => write!(out, ";{wide};5;{index}"),
        Color::Named(name) => match name as usize {
            index @ 0..8 if basic > 0 => write!(out, ";{}", basic + index),
            index @ 8..16 if basic > 0 => write!(out, ";{}", bright + index - 8),
            index @ 0..16 => write!(out, ";{wide};5;{index}"),
            _ => Ok(()),
        },
    };
}

impl Pen {
    pub fn of(cell: &Cell) -> Self {
        let styles = STYLES.iter().map(|(flag, _)| *flag);
        Self {
            letters: cell.fg,
            behind: cell.bg,
            under: cell.underline_color(),
            flags: cell.flags & styles.collect::<Flags>(),
        }
    }

    pub fn is_seen_on_nothing(&self) -> bool {
        let seen = Flags::INVERSE | Flags::ALL_UNDERLINES | Flags::STRIKEOUT;
        self.behind != Color::Named(NamedColor::Background) || self.flags.intersects(seen)
    }

    pub fn put_down(&self, out: &mut Vec<u8>) {
        out.extend(b"\x1b[0");
        for (flag, code) in STYLES {
            if self.flags.contains(flag) {
                let _ = write!(out, ";{code}");
            }
        }
        add_color(out, Place::Letters, self.letters);
        add_color(out, Place::Behind, self.behind);
        if let Some(under) = self.under {
            add_color(out, Place::Under, under);
        }
        out.push(b'm');
    }
}
