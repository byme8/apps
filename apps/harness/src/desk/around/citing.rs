use std::path::Path;

use crate::desk::Desk;
use crate::link::around::cited::{Cited, LineSide};
use crate::server::event::FileDiff;
use crate::thread::citation::{Citation, Side, Source};
use crate::thread::transcript::{Content, Entry, Speaker};
use crate::thread::{Thread, ThreadId};

fn has_lines(diff: &FileDiff, side: LineSide, last: u32) -> bool {
    let text = match side {
        LineSide::Old => diff.old.as_deref().unwrap_or_default(),
        LineSide::New => &diff.new,
    };
    last as usize <= text.lines().count()
}

fn source(entry: &Entry, what: &Cited, thread: &Thread) -> Option<Source> {
    match (what, &entry.content) {
        (Cited::Reply { .. }, Content::Text(text)) if text.speaker == Speaker::Agent => {
            let by = Some(thread.names().of(&entry.harness).to_string());
            Some(Source::Reply { by })
        }
        (
            Cited::Lines {
                path,
                side,
                first,
                last,
                ..
            },
            Content::Tool(tool),
        ) => {
            let is_range = (1..=*last).contains(first);
            let mut of_file = tool.diffs().filter(|diff| diff.path == Path::new(path));
            let is_there = is_range && of_file.any(|diff| has_lines(diff, *side, *last));
            let of = match side {
                LineSide::Old => Side::Old,
                LineSide::New => Side::New,
            };
            is_there.then(|| Source::diff(path, of, *first, *last))
        }
        _ => None,
    }
}

impl Desk {
    pub(super) fn cite(&mut self, thread: ThreadId, entry: u64, what: Cited, comment: String) {
        self.with_thread(thread, |talk| {
            let entries = talk.thread.transcript().entries();
            let entry = entries.iter().find(|one| one.key == entry);
            let Some(source) = entry.and_then(|entry| source(entry, &what, &talk.thread)) else {
                return;
            };
            let (Cited::Reply { text: quote } | Cited::Lines { text: quote, .. }) = what;
            if !quote.trim().is_empty() {
                talk.cite(Citation {
                    quote,
                    comment,
                    source,
                });
            }
        });
    }
}
