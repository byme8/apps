use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::answer::{self, INCOMPLETE, Rows};
use super::project::Project;
use super::symbol::Symbol;
use super::{File, Files};

const LINE_MAX: usize = 160;
const LINE_BEFORE: usize = 60;

struct Use {
    part_only: bool,
    outside: bool,
    row: String,
}

struct Seen<'a> {
    symbol: &'a Symbol,
    whole_word: bool,
    line: usize,
    text: String,
    last: usize,
    lines: usize,
}

#[derive(Default)]
struct InFile<'a> {
    seen: BTreeMap<usize, Seen<'a>>,
    part_only: BTreeSet<usize>,
}

pub fn uses(
    project: &Project,
    files: &Files,
    text: &str,
    partial: bool,
    from: usize,
) -> Result<String, String> {
    if text.trim().is_empty() {
        return Err("Give a name or a text to look for.".into());
    }
    let mut found = Vec::new();
    let mut left_out = 0;
    for (inside, file) in &files.found {
        let here = in_file(file, text, partial);
        left_out += here.part_only.len();
        if here.seen.is_empty() {
            continue;
        }
        let path = project.shown(inside);
        found.extend(here.seen.into_values().map(|seen| Use {
            part_only: !seen.whole_word,
            outside: path.starts_with("../"),
            row: row(&path, &seen),
        }));
    }
    let mut after = String::new();
    if left_out > 0 {
        after = format!(" · {left_out} partial");
    }
    if files.capped {
        after.push_str(INCOMPLETE);
    }
    if found.is_empty() {
        return Ok(format!("0 symbols{after}"));
    }
    found.sort_by_key(|one| (one.part_only, one.outside));
    let words = found.partition_point(|one| !one.part_only);
    let rows = Rows {
        before: "",
        word: "symbol",
        after,
        title: (words < found.len()).then_some((words, "partial:")),
        rows: found.into_iter().map(|one| one.row).collect(),
    };
    rows.page(from)
}

fn in_file<'a>(file: &'a File, text: &str, partial: bool) -> InFile<'a> {
    let source = &file.source;
    let mut spans: Vec<(Range<usize>, &Symbol)> = Vec::new();
    let mut here = InFile::default();
    let mut line = 1;
    let mut counted_to = 0;
    let mut next = 0;
    let mut end = 0;
    while let Some(at) = source[next..].find(text).map(|found| next + found) {
        let whole_word = is_whole(source, at, text);
        let step = if whole_word {
            text.len()
        } else {
            source[at..].chars().next().map_or(1, char::len_utf8)
        };
        next = at + step;
        if !whole_word && at < end {
            continue;
        }
        end = at + text.len();
        if spans.is_empty() {
            owned(&file.symbols, &mut spans);
            spans.sort_by_key(|(span, _)| span.start);
        }
        let is_wanted = whole_word || partial;
        let after = spans.partition_point(|(span, _)| span.start <= at);
        let Some((_, symbol)) = after.checked_sub(1).and_then(|last| spans.get(last)) else {
            continue;
        };
        let first = symbol.own.first().map_or(at, |piece| piece.start);
        if !is_wanted {
            here.part_only.insert(first);
            continue;
        }
        line += source[counted_to..at].matches('\n').count();
        counted_to = at;
        let one = here.seen.entry(first).or_insert_with(|| Seen {
            symbol,
            whole_word,
            line,
            text: line_at(source, at),
            last: line,
            lines: 1,
        });
        if one.last != line {
            one.last = line;
            one.lines += 1;
        }
        if whole_word && !one.whole_word {
            one.whole_word = true;
            one.line = line;
            one.text = line_at(source, at);
        }
    }
    here.part_only
        .retain(|first| !here.seen.contains_key(first));
    here
}

fn owned<'a>(symbols: &'a [Symbol], spans: &mut Vec<(Range<usize>, &'a Symbol)>) {
    for symbol in symbols {
        spans.extend(symbol.own.iter().map(|piece| (piece.clone(), symbol)));
        owned(&symbol.members, spans);
    }
}

fn is_whole(source: &str, at: usize, text: &str) -> bool {
    let joins = |inner: Option<char>, outer: Option<char>| {
        inner.is_some_and(is_word) && outer.is_some_and(is_word)
    };
    !joins(text.chars().next(), source[..at].chars().next_back())
        && !joins(
            text.chars().next_back(),
            source[at + text.len()..].chars().next(),
        )
}

fn is_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

fn line_at(source: &str, at: usize) -> String {
    let start = source[..at].rfind('\n').map_or(0, |before| before + 1);
    let line = source[start..].lines().next().unwrap_or_default();
    let before = source[start..at].trim_start().chars().count();
    let line = line.trim();
    if line.chars().count() <= LINE_MAX || before <= LINE_BEFORE {
        return answer::shortened(line, LINE_MAX);
    }
    let rest: String = line.chars().skip(before - LINE_BEFORE).collect();
    format!("…{}", answer::shortened(&rest, LINE_MAX))
}

fn row(path: &str, seen: &Seen) -> String {
    let more = match seen.lines - 1 {
        0 => String::new(),
        more => format!(" (+{more})"),
    };
    format!(
        "{path}#{} · {} · {}{more}: {}",
        seen.symbol.name,
        seen.symbol.kind.word(),
        seen.line,
        seen.text
    )
}
