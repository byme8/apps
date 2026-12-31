use std::ops::Range;

use super::super::symbol::Symbol;
use super::Place;

const BOM: char = '\u{feff}';

pub type Runs = Vec<Range<usize>>;

pub fn first(source: &str) -> usize {
    if source.starts_with(BOM) {
        BOM.len_utf8()
    } else {
        0
    }
}

pub fn runs(symbol: &Symbol, source: &str) -> Runs {
    let first = first(source);
    let mut runs: Runs = Vec::new();
    for piece in symbol.pieces() {
        let piece = piece.start.max(first)..piece.end;
        match runs.last_mut() {
            Some(last) if last.end == piece.start => last.end = piece.end,
            _ => runs.push(piece),
        }
    }
    runs
}

pub fn trimmed(source: &str, run: &Range<usize>) -> Range<usize> {
    let text = source[run.clone()].trim_end();
    let end = run.start + text.len();
    end - stripped(text).len()..end
}

pub fn stripped(text: &str) -> &str {
    let text = text.trim_end();
    let blank = text.len() - text.trim_start().len();
    &text[text[..blank].rfind('\n').map_or(0, |at| at + 1)..]
}

pub fn ending(source: &str) -> &'static str {
    let all = source.matches('\n').count();
    if source.matches("\r\n").count() * 2 > all {
        "\r\n"
    } else {
        "\n"
    }
}

pub fn with_ending(text: &str, ending: &str) -> String {
    text.replace("\r\n", "\n").replace('\n', ending)
}

pub fn line(source: &str, at: usize) -> usize {
    source[..at].matches('\n').count() + 1
}

pub fn line_text(source: &str, at: usize) -> &str {
    let start = source[..at].rfind('\n').map_or(0, |end| end + 1);
    source[start..].lines().next().unwrap_or_default().trim()
}

pub fn matches(source: &str, run: &Range<usize>, wanted: &str) -> Runs {
    let wanted = wanted.replace("\r\n", "\n");
    let bytes = &source.as_bytes()[..run.end];
    run.clone()
        .filter(|&at| !(bytes[at] == b'\n' && at > run.start && bytes[at - 1] == b'\r'))
        .filter_map(|start| {
            let mut at = start;
            for byte in wanted.bytes() {
                if byte == b'\n' && bytes[at..].starts_with(b"\r\n") {
                    at += 1;
                }
                if bytes.get(at) != Some(&byte) {
                    return None;
                }
                at += 1;
            }
            Some(start..at)
        })
        .collect()
}

pub fn placed(
    source: &str,
    runs: &Runs,
    place: Place,
    text: &str,
    long: bool,
) -> (usize, String, Range<usize>) {
    let run = match place {
        Place::Before => runs.first(),
        Place::After => runs.last(),
    };
    let run = run.map_or(0..0, |run| trimmed(source, run));
    let at = match place {
        Place::Before => run.start,
        Place::After => run.end,
    };
    let asks_blank = match place {
        Place::Before => newlines(&text[text.trim_end().len()..]) > 1,
        Place::After => text[..text.len() - text.trim_start().len()].contains('\n'),
    };
    let body = stripped(text);
    let apart: usize = if long || asks_blank || body.contains('\n') {
        2
    } else {
        1
    };
    let above = &source[first(source).min(at)..at];
    let below = &source[at..];
    let before: usize = match above.trim_end().chars().next_back() {
        None => 0,
        Some('{') => 1,
        Some(_) => apart,
    };
    let after: usize = match below.trim_start().chars().next() {
        None => 0,
        Some('}') => 1,
        Some(_) => apart,
    };
    let above = newlines(&above[above.trim_end().len()..]);
    let below = newlines(&below[..below.len() - below.trim_start().len()]);
    let ending = ending(source);
    let lead = ending.repeat(before.saturating_sub(above));
    let tail = ending.repeat(after.saturating_sub(below));
    let body = with_ending(body, ending);
    let range = lead.len()..lead.len() + body.len();
    (at, format!("{lead}{body}{tail}"), range)
}

fn newlines(text: &str) -> usize {
    text.matches('\n').count()
}
