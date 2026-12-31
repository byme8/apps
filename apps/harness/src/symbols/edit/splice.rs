use std::ops::Range;

use super::space;

#[derive(Clone, Debug)]
pub struct Splice {
    pub range: Range<usize>,
    pub text: String,
    pub body: Option<Range<usize>>,
    pub of: String,
    pub around: Vec<String>,
    pub in_container: bool,
    pub deleted: Option<String>,
    pub symbol: Option<Range<usize>>,
}

#[derive(Debug)]
pub struct Touched {
    pub range: Range<usize>,
    pub old: Option<Range<usize>>,
    pub new: Range<usize>,
    pub in_container: bool,
}

pub fn apply(source: &str, mut splices: Vec<Splice>) -> Result<(String, Vec<Touched>), String> {
    splices.sort_by_key(|splice| (splice.range.start, splice.range.end));
    for pair in splices.windows(2) {
        if pair[1].range.start < pair[0].range.end {
            return Err(overlap(&pair[0].of, &pair[1].of));
        }
    }
    let mut new = String::with_capacity(source.len());
    let mut touched = Vec::new();
    let mut done = 0;
    let splices = tidied(source, joined(splices));
    for splice in &splices {
        new.push_str(&source[done..splice.range.start]);
        if let Some(body) = &splice.body {
            let range = new.len() + body.start..new.len() + body.end;
            let symbol = splice.symbol.as_ref();
            touched.push(Touched {
                new: symbol.map_or(range.clone(), |symbol| {
                    moved(&splices, symbol.start)..moved(&splices, symbol.end)
                }),
                range,
                old: symbol.cloned(),
                in_container: splice.in_container,
            });
        }
        new.push_str(&splice.text);
        done = splice.range.end;
    }
    new.push_str(&source[done..]);
    Ok((new, touched))
}

fn moved(splices: &[Splice], at: usize) -> usize {
    let mut gained = 0;
    let mut lost = 0;
    for splice in splices {
        if splice.range.end <= at {
            gained += splice.text.len();
            lost += splice.range.len();
        } else if splice.range.start < at {
            return splice.range.start + gained - lost;
        } else {
            break;
        }
    }
    at + gained - lost
}

fn overlap(one: &str, other: &str) -> String {
    if one == other {
        return format!("Two changes of {one} overlap. Make them one change.");
    }
    format!("The changes of {one} and {other} overlap. Make them one change, or two edits.")
}

fn joined(splices: Vec<Splice>) -> Vec<Splice> {
    let mut joined: Vec<Splice> = Vec::new();
    for splice in splices {
        match joined.last_mut() {
            Some(last)
                if last.body.is_none()
                    && splice.body.is_none()
                    && last.range.end == splice.range.start =>
            {
                last.range.end = splice.range.end;
            }
            _ => joined.push(splice),
        }
    }
    joined
}

fn tidied(source: &str, mut splices: Vec<Splice>) -> Vec<Splice> {
    let mut floor = space::first(source);
    for at in 0..splices.len() {
        let next = splices.get(at + 1).map(|next| next.range.start);
        let splice = &mut splices[at];
        if splice.body.is_none() {
            splice.range.start = tidy(source, &splice.range, floor, next);
        }
        floor = splice.range.end;
    }
    splices
}

fn tidy(source: &str, range: &Range<usize>, floor: usize, next: Option<usize>) -> usize {
    let below = source[range.end..].trim_start();
    let below_at = source.len() - below.len();
    let ends = below.is_empty();
    let closes = ends || below.starts_with('}');
    if !closes || next.is_some_and(|next| next <= below_at) {
        return range.start;
    }
    let above = &source[floor..range.start];
    let text = floor + above.trim_end().len();
    match source[text..range.start].find('\n') {
        Some(_) if ends && !source.ends_with('\n') => text,
        Some(first) => text + first + 1,
        None => range.start,
    }
}
