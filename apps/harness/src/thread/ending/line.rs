use crate::thread::transcript::{Content, Entry, Speaker};

const LONGEST: usize = 120;

fn plain(line: &str) -> String {
    let line = line.replace("**", "").replace('`', "");
    let line = line.trim_start_matches(|c: char| c == '#' || c == '>' || c.is_whitespace());
    line.trim_end().to_string()
}

pub fn cut(line: &str) -> String {
    if line.chars().count() <= LONGEST {
        return line.to_string();
    }
    let kept: String = line.chars().take(LONGEST - 1).collect();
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

pub fn reply_since(entries: &[Entry], since: u64) -> Option<String> {
    let new = || entries.iter().rev().take_while(|entry| entry.key > since);
    let spoken = new().find_map(spoken);
    spoken.or_else(|| new().find_map(shown))
}
