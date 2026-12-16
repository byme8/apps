use std::fmt::Write as _;

use gpui::Rgba;
use ui_kit_gpui::diff_view::StyleSpan;
use ui_kit_gpui::theme::{self, ModeKind, hex, palette};

pub const BIG_LINES: usize = 50_000;

pub const OLD: &str = r#"use std::collections::HashMap;

pub struct Cache {
    entries: HashMap<String, Entry>,
    limit: usize,
}

impl Cache {
    pub fn new(limit: usize) -> Self {
        Cache { entries: HashMap::new(), limit }
    }

    pub fn get(&self, key: &str) -> Option<&Entry> {
        self.entries.get(key)
    }

    // Drops the oldest entry when the cache is full.
    pub fn insert(&mut self, key: String, entry: Entry) {
        if self.entries.len() >= self.limit {
            self.evict();
        }
        self.entries.insert(key, entry);
    }

    fn evict(&mut self) {
        let oldest = self.entries.keys().next().cloned();
        if let Some(key) = oldest {
            self.entries.remove(&key);
        }
    }
}
"#;

pub const NEW: &str = r#"use std::collections::HashMap;
use std::time::Instant;

pub struct Cache {
    entries: HashMap<String, Entry>,
    capacity: usize,
}

impl Cache {
    pub fn new(capacity: usize) -> Self {
        Cache { entries: HashMap::new(), capacity }
    }

    pub fn get(&self, key: &str) -> Option<&Entry> {
        self.entries.get(key)
    }

    // Drops the least recently used entry when the cache is full.
    pub fn insert(&mut self, key: String, entry: Entry) {
        if self.entries.len() >= self.capacity {
            self.evict();
        }
        self.entries.insert(key, entry);
    }

    fn evict(&mut self) {
        let oldest = self.entries.iter().min_by_key(|(_, e)| e.used).map(|(k, _)| k.clone());
        if let Some(key) = oldest {
            self.entries.remove(&key);
        }
    }
}
"#;

const KEYWORDS: &[&str] = &[
    "use", "pub", "struct", "impl", "fn", "let", "if", "mut", "self", "Self", "Some",
];

fn syntax_colors() -> (Rgba, Rgba) {
    match theme::mode() {
        ModeKind::Dark => (hex(0xB7A2FF), hex(0xE6C07B)),
        ModeKind::Light => (hex(0x6F42C1), hex(0x986801)),
    }
}

pub fn spans_for(lines: &[&str]) -> Vec<Vec<StyleSpan>> {
    let (keyword, string) = syntax_colors();
    let comment = palette().text_dim;
    lines
        .iter()
        .map(|line| {
            let mut out = Vec::new();
            let code_end = line.find("//").unwrap_or(line.len());
            if code_end < line.len() {
                out.push(StyleSpan {
                    range: code_end..line.len(),
                    color: comment.into(),
                });
            }
            let code = &line[..code_end];
            let mut quote = None;
            for (i, c) in code.char_indices() {
                if c == '"' {
                    match quote.take() {
                        Some(start) => out.push(StyleSpan {
                            range: start..i + 1,
                            color: string.into(),
                        }),
                        None => quote = Some(i),
                    }
                }
            }
            let mut at = 0;
            for word in code.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
                if KEYWORDS.contains(&word) {
                    out.push(StyleSpan {
                        range: at..at + word.len(),
                        color: keyword.into(),
                    });
                }
                at += word.len() + 1;
            }
            out
        })
        .collect()
}

pub fn big_pair() -> (String, String) {
    let (mut old, mut new) = (String::new(), String::new());
    for i in 0..BIG_LINES {
        let line = if i % 40 == 0 {
            format!("fn block_{i}(input: &str) -> usize {{")
        } else if i % 40 == 39 {
            "}".to_owned()
        } else {
            format!(
                "    let value_{i} = compute({i}, \"item {i}\"); // step {}",
                i % 7
            )
        };
        let _ = writeln!(old, "{line}");
        match i {
            i if i % 4999 == 17 => {}
            i if i % 997 == 5 => {
                let _ = writeln!(new, "{}", line.replace("compute", "compute_fast"));
            }
            i if i % 3001 == 9 => {
                let _ = writeln!(new, "{line}");
                let _ = writeln!(new, "    let extra_{i} = value_{i} * 2;");
                let _ = writeln!(new, "    log(\"added after {i}\");");
            }
            _ => {
                let _ = writeln!(new, "{line}");
            }
        }
    }
    (old, new)
}
