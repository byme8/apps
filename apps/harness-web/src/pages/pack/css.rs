use std::path::Path;

use super::Packer;
use super::find::Kind;

const IMPORT: &str = "@import";
const URL: &str = "url(";
const COMMENT: &str = "/*";

enum Next {
    Import,
    Url,
    Comment,
}

fn begins_with(css: &[u8], word: &str) -> bool {
    css.get(..word.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(word.as_bytes()))
}

fn next(css: &str) -> Option<(usize, Next)> {
    let css = css.as_bytes();
    (0..css.len()).find_map(|at| {
        let (word, what) = match css[at] {
            b'/' => (COMMENT, Next::Comment),
            b'@' => (IMPORT, Next::Import),
            b'u' | b'U' => (URL, Next::Url),
            _ => return None,
        };
        begins_with(&css[at..], word).then_some((at, what))
    })
}

fn quoted(css: &str) -> Option<(&str, usize)> {
    let quote = css.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let end = css[1..].find(quote)? + 1;
    Some((&css[1..end], end + 1))
}

fn address(css: &str) -> Option<(&str, usize)> {
    let start = css.len() - css.trim_start().len();
    if let Some((address, length)) = quoted(&css[start..]) {
        let close = css[start + length..].find(')')?;
        return Some((address, start + length + close + 1));
    }
    let close = css.find(')')?;
    Some((css[..close].trim(), close + 1))
}

impl Packer<'_> {
    pub fn css(&mut self, css: &str, base: &Path, depth: usize) -> String {
        let mut packed = String::with_capacity(css.len());
        let mut rest = css;
        let mut is_import = false;
        while let Some((at, what)) = next(rest).filter(|_| !self.has_given_up()) {
            match what {
                Next::Comment => {
                    let end = rest[at..].find("*/").map_or(rest.len(), |end| at + end + 2);
                    packed.push_str(&rest[..end]);
                    rest = &rest[end..];
                }
                Next::Import => {
                    let end = at + IMPORT.len();
                    packed.push_str(&rest[..end]);
                    let after = rest[end..].trim_start();
                    rest = &rest[end..];
                    is_import = begins_with(after.as_bytes(), URL);
                    if let Some((named, length)) = quoted(after) {
                        let new = self.linked(named, base, Kind::Style, depth);
                        packed.push_str(&format!(" \"{}\"", new.as_deref().unwrap_or(named)));
                        rest = &after[length..];
                    }
                }
                Next::Url => {
                    packed.push_str(&rest[..at]);
                    let inner = &rest[at + URL.len()..];
                    let Some((named, length)) = address(inner) else {
                        packed.push_str(&rest[at..]);
                        return packed;
                    };
                    let kind = if std::mem::take(&mut is_import) {
                        Kind::Style
                    } else {
                        Kind::PictureOrFont
                    };
                    match self.linked(named, base, kind, depth) {
                        Some(new) => packed.push_str(&format!("url(\"{new}\")")),
                        None => packed.push_str(&rest[at..at + URL.len() + length]),
                    }
                    rest = &inner[length..];
                }
            }
        }
        packed.push_str(rest);
        packed
    }
}
