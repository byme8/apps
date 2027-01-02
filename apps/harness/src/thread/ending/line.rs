use crate::thread::transcript::{Content, Entry, Speaker};

const LONGEST: usize = 120;
const LONGEST_END: usize = 300;

fn plain(line: &str) -> String {
    let line = line.replace("**", "").replace('`', "");
    let line = line.trim_start_matches(|c: char| c == '#' || c == '>' || c.is_whitespace());
    line.trim_end().to_string()
}

pub fn cut(line: &str) -> String {
    cut_at(line, LONGEST)
}

pub fn cut_at(line: &str, longest: usize) -> String {
    if line.chars().count() <= longest {
        return line.to_string();
    }
    let kept: String = line.chars().take(longest - 1).collect();
    format!("{}…", kept.trim_end())
}

pub fn line_of(text: &str) -> String {
    let mut lines = text.lines().map(str::trim);
    cut(lines.find(|line| !line.is_empty()).unwrap_or_default())
}

fn spoken(entry: &Entry) -> Option<String> {
    let text = entry.text().filter(|text| text.speaker == Speaker::Agent)?;
    let mut lines = text.text.lines().map(plain);
    lines
        .find(|line: &String| !line.is_empty())
        .map(|line| cut(&line))
}

fn shown(entry: &Entry) -> Option<String> {
    match &entry.content {
        Content::Page(page) => Some(line_of(&page.title)),
        Content::Text(_) | Content::Tool(_) | Content::Plan(_) => None,
    }
}

fn end_of(text: &str) -> String {
    let words: Vec<String> = text.lines().map(plain).collect();
    let words = words.join(" ");
    let words: Vec<&str> = words.split_whitespace().collect();
    let words = words.join(" ");
    let over = words.chars().count().saturating_sub(LONGEST_END);
    if over == 0 {
        return words;
    }
    let end: String = words.chars().skip(over + 1).collect();
    let end = end.split_once(' ').map_or(&*end, |(_, rest)| rest);
    format!("…{end}")
}

pub enum LastSaid {
    Words(String),
    Page { entry: u64, title: String },
}

impl LastSaid {
    pub fn words(
        self,
        words_of: impl FnOnce(u64) -> Result<String, String>,
    ) -> Result<String, String> {
        match self {
            Self::Words(words) => Ok(words),
            Self::Page { entry, title } => {
                let words = words_of(entry)?;
                Ok(end_of(if words.is_empty() { &title } else { &words }))
            }
        }
    }
}

pub fn last_said(entries: &[Entry], since: u64) -> LastSaid {
    let mut new = entries.iter().rev().take_while(|entry| entry.key > since);
    let last = new.find_map(|entry| match &entry.content {
        Content::Page(page) => Some(LastSaid::Page {
            entry: entry.key,
            title: page.title.clone(),
        }),
        Content::Text(text) if text.speaker == Speaker::Agent => {
            Some(LastSaid::Words(end_of(&text.text)))
        }
        Content::Text(_) | Content::Tool(_) | Content::Plan(_) => None,
    });
    last.unwrap_or_else(|| LastSaid::Words(String::new()))
}

pub fn reply_since(entries: &[Entry], since: u64) -> Option<String> {
    let new = || entries.iter().rev().take_while(|entry| entry.key > since);
    let spoken = new().find_map(spoken);
    spoken.or_else(|| new().find_map(shown))
}
