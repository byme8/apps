use crate::harness::names::Names;
use crate::thread::context::is_told;
use crate::thread::context::text::{length, who, with_pictures};
use crate::thread::transcript::{Content, Entry};

const MOST: usize = 8;
const LONGEST: usize = 6_000;
const LONGEST_START: usize = LONGEST / 3;
const LEFT_OUT: &str = "[The middle is left out.]";

enum Body {
    Text(String),
    Page(u64),
}

pub struct Piece {
    head: String,
    body: Body,
}

pub(super) fn shortened(text: &str) -> String {
    let over = length(text).saturating_sub(LONGEST);
    if over == 0 {
        return text.to_string();
    }
    let start: String = text.chars().take(LONGEST_START).collect();
    let end: String = text.chars().skip(LONGEST_START + over).collect();
    format!("{start}\n{LEFT_OUT}\n{end}")
}

fn piece(entry: &Entry, names: &Names) -> Option<Piece> {
    let (position, who) = (entry.key, who(entry, names));
    match &entry.content {
        Content::Text(text) => Some(Piece {
            head: format!("[{position}] {who}:"),
            body: Body::Text(with_pictures(text)),
        }),
        Content::Page(page) => Some(Piece {
            head: format!("[{position}] {who}, a page \u{201C}{}\u{201D}:", page.title),
            body: Body::Page(position),
        }),
        Content::Tool(_) | Content::Plan(_) => None,
    }
}

pub fn pieces(entries: &[Entry], since: u64, names: &Names) -> Vec<Piece> {
    let new = entries.iter().rev().take_while(|entry| entry.key > since);
    let told = new.filter(|entry| is_told(entry));
    let last = told.filter_map(|entry| piece(entry, names)).take(MOST);
    let mut last: Vec<Piece> = last.collect();
    last.reverse();
    last
}

impl Piece {
    pub fn written(self, words_of: impl FnOnce(u64) -> Result<String, String>) -> String {
        let text = match self.body {
            Body::Text(text) => text,
            Body::Page(entry) => words_of(entry).unwrap_or_default(),
        };
        format!("{}\n{}", self.head, shortened(text.trim()))
    }
}
