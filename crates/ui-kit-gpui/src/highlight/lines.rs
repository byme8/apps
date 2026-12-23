use std::cell::RefCell;
use std::ops::Range;

use tree_sitter::Parser;
use tree_sitter_highlight::{HighlightEvent, Highlighter};

use super::Lang;
use super::config;
use crate::syntax::SyntaxRole;

pub type LineSpans = Vec<(Range<usize>, SyntaxRole)>;

thread_local! {
    static HIGHLIGHTER: RefCell<Highlighter> = RefCell::new(Highlighter::new());
}

struct Lines<'a> {
    text: &'a str,
    starts: Vec<usize>,
    out: Vec<LineSpans>,
    cursor: usize,
}

impl Lines<'_> {
    fn content_end(&self, line: usize) -> usize {
        let end = self
            .starts
            .get(line + 1)
            .map_or(self.text.len(), |&next| next - 1);
        let start = self.starts[line];
        if end > start && self.text.as_bytes()[end - 1] == b'\r' {
            end - 1
        } else {
            end
        }
    }

    fn push(&mut self, mut start: usize, end: usize, role: SyntaxRole) {
        if role == SyntaxRole::Plain {
            return;
        }
        while self.cursor + 1 < self.starts.len() && self.starts[self.cursor + 1] <= start {
            self.cursor += 1;
        }
        while start < end && self.cursor < self.out.len() {
            let line_start = self.starts[self.cursor];
            let stop = end.min(self.content_end(self.cursor));
            if stop > start {
                let range = start - line_start..stop - line_start;
                let spans = &mut self.out[self.cursor];
                match spans.last_mut() {
                    Some((last, r)) if *r == role && last.end == range.start => {
                        last.end = range.end
                    }
                    _ => spans.push((range, role)),
                }
            }
            match self.starts.get(self.cursor + 1) {
                Some(&next) if next < end => {
                    start = next;
                    self.cursor += 1;
                }
                _ => break,
            }
        }
    }
}

pub fn fits(lang: Lang, text: &str) -> bool {
    let Some(config) = config::config(lang) else {
        return false;
    };
    let mut parser = Parser::new();
    parser.set_language(&config.language).is_ok()
        && parser
            .parse(text, None)
            .is_some_and(|tree| !tree.root_node().has_error())
}

pub fn highlight(lang: Lang, text: &str) -> Vec<LineSpans> {
    let mut starts = vec![0];
    starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
    let mut lines = Lines {
        text,
        out: vec![Vec::new(); text.lines().count()],
        starts,
        cursor: 0,
    };
    let Some(config) = config::config(lang) else {
        return lines.out;
    };
    HIGHLIGHTER.with_borrow_mut(|highlighter| {
        let Ok(events) = highlighter.highlight(config, text.as_bytes(), None, |_| None) else {
            return;
        };
        let mut stack: Vec<SyntaxRole> = Vec::new();
        for event in events {
            match event {
                Ok(HighlightEvent::HighlightStart(h)) => stack.push(config::role(h.0)),
                Ok(HighlightEvent::HighlightEnd) => {
                    stack.pop();
                }
                Ok(HighlightEvent::Source { start, end }) => {
                    lines.push(
                        start,
                        end,
                        stack.last().copied().unwrap_or(SyntaxRole::Plain),
                    );
                }
                Err(_) => break,
            }
        }
    });
    lines.out
}
