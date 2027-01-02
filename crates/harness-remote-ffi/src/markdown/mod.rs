mod cursor;
mod inline;

use cursor::{Cursor, Top};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, uniffi::Record)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Span {
    pub text: String,
    pub style: Style,
    pub link: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Align {
    Start,
    Center,
    End,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Item {
    pub task: Option<bool>,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Block {
    Heading {
        level: u8,
        spans: Vec<Span>,
    },
    Paragraph {
        spans: Vec<Span>,
    },
    Listing {
        start: Option<u64>,
        items: Vec<Item>,
    },
    Quote {
        blocks: Vec<Block>,
    },
    Code {
        text: String,
        language: Option<String>,
    },
    Table {
        aligns: Vec<Align>,
        head: Vec<Vec<Span>>,
        rows: Vec<Vec<Vec<Span>>>,
    },
    Rule,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Parsed {
    pub blocks: Vec<Block>,
    pub settled: u32,
    pub last: u32,
}

fn has_empty_line_before(text: &str, line: usize) -> bool {
    let Some(before) = text[..line].strip_suffix('\n') else {
        return false;
    };
    let start = before.rfind('\n').map_or(0, |at| at + 1);
    before[start..].trim().is_empty()
}

fn settled(text: &str, blocks: &[Block], tops: &[Top]) -> (usize, usize) {
    for top in tops.iter().rev().filter(|top| top.before > 0) {
        let line = text[..top.at].rfind('\n').map_or(0, |at| at + 1);
        let follows_list = matches!(blocks[top.before - 1], Block::Listing { .. });
        if !follows_list && has_empty_line_before(text, line) {
            return (top.before, line);
        }
    }
    (0, 0)
}

#[uniffi::export]
pub fn markdown(text: &str) -> Parsed {
    let (blocks, tops) = Cursor::new(text).all();
    let (settled, line) = settled(text, &blocks, &tops);
    Parsed {
        blocks,
        settled: settled as u32,
        last: text[..line].encode_utf16().count() as u32,
    }
}
