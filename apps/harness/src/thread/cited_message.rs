use std::iter::Peekable;
use std::str::Split;

use super::citation::{BEFORE_EDIT, Citation, Side, Source};

const REPLY: &str = "your reply";
const REPLY_OF: &str = "a reply of ";
const MESSAGE: &str = "**Message:**";
const ESCAPE: char = '\\';
const FENCE: char = '`';
const SHORTEST_FENCE: usize = 3;

type Lines<'a> = Peekable<Split<'a, char>>;

fn write_source(source: &Source) -> String {
    match source {
        Source::Reply { by: None } => REPLY.to_string(),
        Source::Reply { by: Some(agent) } => format!("{REPLY_OF}{agent}"),
        Source::Diff {
            file,
            side,
            first,
            last,
        } => {
            let lines = if first == last {
                format!("line {first}")
            } else {
                format!("lines {first}\u{2013}{last}")
            };
            format!("`{file}`, {lines}{}", side.suffix())
        }
    }
}

fn read_source(written: &str) -> Option<Source> {
    if written == REPLY {
        return Some(Source::Reply { by: None });
    }
    if let Some(agent) = written.strip_prefix(REPLY_OF) {
        let by = Some(agent.to_string());
        return Some(Source::Reply { by });
    }
    let (file, place) = written.strip_prefix(FENCE)?.rsplit_once("`, ")?;
    let (lines, side) = match place.strip_suffix(BEFORE_EDIT) {
        Some(lines) => (lines, Side::Old),
        None => (place, Side::New),
    };
    let (first, last) = match lines.strip_prefix("lines ") {
        Some(lines) => lines.split_once('\u{2013}')?,
        None => {
            let line = lines.strip_prefix("line ")?;
            (line, line)
        }
    };
    let (first, last) = (first.parse::<u32>().ok()?, last.parse::<u32>().ok()?);
    Some(Source::diff(file, side, first, last))
}

fn heading(number: usize, source: &Source) -> String {
    format!("**Citation {number}**, from {}:", write_source(source))
}

fn read_heading(line: &str) -> Option<(usize, Source)> {
    let (number, source) = line.strip_prefix("**Citation ")?.split_once("**, from ")?;
    let number = number.parse::<usize>().ok()?;
    let source = read_source(source.strip_suffix(':')?)?;
    (heading(number, &source) == line).then_some((number, source))
}

fn is_mark(line: &str) -> bool {
    line == MESSAGE || read_heading(line).is_some()
}

fn escaped(line: &str) -> String {
    if is_mark(line.trim_start_matches(ESCAPE)) {
        format!("{ESCAPE}{line}")
    } else {
        line.to_string()
    }
}

fn unescaped(line: &str) -> &str {
    match line.strip_prefix(ESCAPE) {
        Some(rest) if is_mark(line.trim_start_matches(ESCAPE)) => rest,
        _ => line,
    }
}

fn fence_for(quote: &str) -> String {
    let runs = quote.split(|c: char| c != FENCE).map(str::len);
    let longest = runs.max().unwrap_or(0);
    FENCE.to_string().repeat(SHORTEST_FENCE.max(longest + 1))
}

fn write_quote(source: &Source, quote: &str) -> String {
    match source {
        Source::Reply { .. } => {
            let quoted = quote.split('\n').map(|line| match line {
                "" => ">".to_string(),
                line => format!("> {line}"),
            });
            quoted.collect::<Vec<_>>().join("\n")
        }
        Source::Diff { .. } => {
            let fence = fence_for(quote);
            format!("{fence}\n{quote}\n{fence}")
        }
    }
}

fn read_quote(source: &Source, lines: &mut Lines<'_>) -> Option<String> {
    let mut quote = Vec::new();
    match source {
        Source::Reply { .. } => {
            while let Some(line) = lines.next_if(|line| line.starts_with('>')) {
                quote.push(match line {
                    ">" => "",
                    line => line.strip_prefix("> ")?,
                });
            }
        }
        Source::Diff { .. } => {
            let fence = lines.next()?;
            if fence.len() < SHORTEST_FENCE || fence.contains(|c: char| c != FENCE) {
                return None;
            }
            loop {
                match lines.next()? {
                    line if line == fence => break,
                    line => quote.push(line),
                }
            }
        }
    }
    (!quote.is_empty()).then(|| quote.join("\n"))
}

pub fn compose(citations: &[Citation], text: &str) -> String {
    if citations.is_empty() {
        let mistaken = parse(text).is_some();
        return if mistaken {
            format!("{ESCAPE}{text}")
        } else {
            text.to_string()
        };
    }
    let mut parts = Vec::new();
    for (at, citation) in citations.iter().enumerate() {
        parts.push(heading(at + 1, &citation.source));
        parts.push(write_quote(&citation.source, &citation.quote));
        if !citation.comment.is_empty() {
            let comment = citation.comment.split('\n').map(escaped);
            parts.push(comment.collect::<Vec<_>>().join("\n"));
        }
    }
    if !text.is_empty() {
        parts.push(MESSAGE.to_string());
        parts.push(text.to_string());
    }
    parts.join("\n\n")
}

pub fn parse(message: &str) -> Option<(Vec<Citation>, String)> {
    let bare = message.trim_start_matches(ESCAPE);
    match message.strip_prefix(ESCAPE) {
        Some(plain) => parse_cited(bare).map(|_| (Vec::new(), plain.to_string())),
        None => parse_cited(bare),
    }
}

fn parse_cited(message: &str) -> Option<(Vec<Citation>, String)> {
    let mut lines = message.split('\n').peekable();
    let mut citations = Vec::new();
    let mut mark = lines.next()?;
    while mark != MESSAGE {
        let (number, source) = read_heading(mark)?;
        if number != citations.len() + 1 || !lines.next()?.is_empty() {
            return None;
        }
        let quote = read_quote(&source, &mut lines)?;
        let (comment, next) = read_comment(&mut lines)?;
        citations.push(Citation {
            quote,
            comment,
            source,
        });
        match next {
            Some(next) => mark = next,
            None => return Some((citations, String::new())),
        }
    }
    if citations.is_empty() || !lines.next()?.is_empty() {
        return None;
    }
    Some((citations, lines.collect::<Vec<_>>().join("\n")))
}

fn read_comment<'a>(lines: &mut Lines<'a>) -> Option<(String, Option<&'a str>)> {
    match lines.next() {
        None => return Some((String::new(), None)),
        Some("") => {}
        Some(_) => return None,
    }
    let mut comment = Vec::new();
    for line in lines.by_ref() {
        if is_mark(line) {
            let parted = comment.is_empty() || comment.pop() == Some("");
            return parted.then(|| (comment.join("\n"), Some(line)));
        }
        comment.push(unescaped(line));
    }
    Some((comment.join("\n"), None))
}
