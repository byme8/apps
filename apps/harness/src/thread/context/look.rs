use std::borrow::Cow;
use std::sync::Arc;

use super::is_told;
use super::text::{head, length, who, with_pictures};
use crate::harness::names::Names;
use crate::server::event::{FileDiff, ToolContent, ToolInput};
use crate::thread::transcript::{Content, Entry, Transcript};

pub const AT_ONCE: usize = 1_000_000;

const MOST: usize = 20;
const AROUND: usize = 150;
pub const LONGEST: usize = 30_000;
const BETWEEN: &str = "\n\n";
const NOT_FOUND: &str = "Nothing in this conversation has all of these words.";
const NOTHING_THERE: &str = "There is no entry at or after this position.";
const MORE: &str = "There are more matches. Search for more words to narrow it down.";

pub struct Search {
    words: Vec<Vec<char>>,
    names: Arc<Names>,
    asked_at: Option<u64>,
    before: u64,
    found: Vec<(u64, String)>,
    has_more: bool,
}

fn lower(letter: char) -> char {
    if letter.is_ascii() {
        letter.to_ascii_lowercase()
    } else {
        letter.to_lowercase().next().unwrap_or(letter)
    }
}

fn find(text: &str, word: &[char]) -> Option<usize> {
    let first = *word.first()?;
    let starts = text.char_indices().filter(|(_, c)| lower(*c) == first);
    let mut starts = starts.map(|(at, _)| at);
    starts.find(|at| {
        let mut letters = text[*at..].chars().map(lower);
        word.iter().all(|wanted| letters.next() == Some(*wanted))
    })
}

fn around(text: &str, at: usize) -> String {
    let (before, after) = text.split_at(at);
    let start = before.char_indices().rev().nth(AROUND - 1);
    let start = start.map_or(0, |(start, _)| start);
    let end = after.char_indices().nth(AROUND);
    let end = end.map_or(text.len(), |(end, _)| at + end);
    let open = if start > 0 { "\u{2026}" } else { "" };
    let close = if end < text.len() { "\u{2026}" } else { "" };
    format!("{open}{}{close}", &text[start..end])
}

fn parts(entry: &Entry) -> Vec<Cow<'_, str>> {
    let tool = match &entry.content {
        Content::Text(text) => return vec![Cow::from(&text.text)],
        Content::Page(page) => return vec![Cow::from(page.line())],
        Content::Plan(_) => return Vec::new(),
        Content::Tool(tool) => tool,
    };
    let mut parts = vec![Cow::from(&tool.title)];
    parts.extend(tool.paths.iter().map(|path| path.to_string_lossy()));
    parts.extend(tool.input.iter().map(|input| match input {
        ToolInput::Command(text) | ToolInput::Fields(text) => Cow::from(text),
    }));
    for content in &tool.content {
        match content {
            ToolContent::Text(text) => parts.push(Cow::from(text)),
            ToolContent::Diff(FileDiff { path, old, new }) => {
                parts.push(path.to_string_lossy());
                parts.extend(old.as_ref().map(Cow::from));
                parts.push(Cow::from(new));
            }
            ToolContent::Other(_) => {}
        }
    }
    parts
}

impl Search {
    pub fn new(words: &str, names: Arc<Names>, asked_at: Option<u64>) -> Self {
        let words = words.split_whitespace();
        Self {
            words: words
                .map(|word| word.chars().map(lower).collect())
                .collect(),
            names,
            asked_at,
            before: u64::MAX,
            found: Vec::new(),
            has_more: false,
        }
    }

    fn excerpt(&self, parts: &[Cow<'_, str>]) -> Option<String> {
        let mut shown = None;
        for word in &self.words {
            let mut hits = parts.iter();
            let hit = hits.find_map(|part| find(part, word).map(|at| (part, at)))?;
            shown.get_or_insert(hit);
        }
        shown.map(|(part, at)| around(part, at))
    }

    pub fn go_on(&mut self, transcript: &Transcript, characters: usize) -> bool {
        let last_break = transcript.last_break();
        self.found.retain(|(position, _)| *position > last_break);
        if self.words.is_empty() {
            return false;
        }
        let entries = transcript.entries();
        let end = entries.partition_point(|entry| entry.key < self.before);
        let mut left = characters;
        for entry in entries[..end].iter().rev() {
            if entry.key <= last_break {
                return false;
            }
            if left == 0 {
                return true;
            }
            self.before = entry.key;
            if !is_told(entry) || self.asked_at == Some(entry.key) {
                continue;
            }
            let parts = parts(entry);
            left = left.saturating_sub(parts.iter().map(|part| part.len()).sum());
            let Some(excerpt) = self.excerpt(&parts) else {
                continue;
            };
            if self.found.len() == MOST {
                self.has_more = true;
                return false;
            }
            let who = who(entry, &self.names);
            let match_ = format!("[{}] {who}:\n{excerpt}", entry.key);
            self.found.push((entry.key, match_));
        }
        false
    }

    pub fn answer(self) -> String {
        if self.found.is_empty() {
            return NOT_FOUND.to_string();
        }
        let mut answer: Vec<String> = self.found.into_iter().map(|(_, text)| text).collect();
        answer.extend(self.has_more.then(|| MORE.to_string()));
        answer.join(BETWEEN)
    }
}

fn body(entry: &Entry) -> String {
    let tool = match &entry.content {
        Content::Text(text) => return with_pictures(text),
        Content::Plan(_) | Content::Page(_) => return String::new(),
        Content::Tool(tool) => tool,
    };
    let mut lines: Vec<String> = Vec::new();
    lines.extend(tool.paths.iter().map(|path| path.display().to_string()));
    lines.extend(tool.input.iter().map(|input| match input {
        ToolInput::Command(command) => format!("$ {command}"),
        ToolInput::Fields(fields) => fields.clone(),
    }));
    lines.extend(tool.content.iter().filter_map(|content| match content {
        ToolContent::Text(text) => Some(text.clone()),
        ToolContent::Diff(FileDiff { path, old, new }) => {
            let path = path.display();
            Some(match old {
                Some(old) => format!("{path}, before:\n{old}\n{path}, after:\n{new}"),
                None => format!("{path}, new:\n{new}"),
            })
        }
        ToolContent::Other(_) => None,
    }));
    lines.join("\n")
}

fn skip(text: &str, characters: usize) -> &str {
    let start = text.char_indices().nth(characters);
    start.map_or("", |(start, _)| &text[start..])
}

pub fn read(
    transcript: &Transcript,
    position: u64,
    count: usize,
    from: usize,
    names: &Names,
) -> String {
    read_within(LONGEST, transcript, position, count, from, names)
}

pub fn read_within(
    mut room: usize,
    transcript: &Transcript,
    position: u64,
    count: usize,
    from: usize,
    names: &Names,
) -> String {
    let last_break = transcript.last_break();
    if position < last_break {
        return NOTHING_THERE.to_string();
    }
    let entries = transcript.entries().iter();
    let entries = entries.filter(|entry| entry.key > last_break && entry.key >= position);
    let mut answer: Vec<String> = Vec::new();
    for (at, entry) in entries.filter(|entry| is_told(entry)).enumerate() {
        let position = entry.key;
        if at >= count.max(1) {
            answer.push(format!("Go on with position {position}."));
            break;
        }
        let from = if at == 0 { from } else { 0 };
        let head = head(entry, names);
        let body = body(entry);
        let rest = skip(&body, from);
        let left = room.saturating_sub(length(&head) + 1 + BETWEEN.len());
        let size = length(rest);
        if size <= left {
            answer.push(format!("{head}\n{rest}").trim_end().to_string());
            room = left - size;
            continue;
        }
        if at == 0 {
            let piece: String = rest.chars().take(left).collect();
            answer.push(format!("{head}\n{piece}"));
            let next = from + left;
            answer.push(format!("Go on with position {position}, from {next}."));
        } else {
            answer.push(format!("Go on with position {position}."));
        }
        break;
    }
    if answer.is_empty() {
        return NOTHING_THERE.to_string();
    }
    answer.join(BETWEEN)
}
