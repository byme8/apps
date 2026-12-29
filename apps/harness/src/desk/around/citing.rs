use std::path::Path;

use crate::desk::Desk;
use crate::link::around::cited::{Cited, Citing, LineSide};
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
    pub(super) fn citation(&self, citing: Citing) -> Option<Citation> {
        let Citing {
            thread,
            entry,
            what,
            comment,
        } = citing;
        let thread = &self.talks.get(&ThreadId(thread))?.thread;
        let mut entries = thread.transcript().entries().iter();
        let entry = entries.find(|one| one.key == entry)?;
        let source = source(entry, &what, thread)?;
        let (Cited::Reply { text: quote } | Cited::Lines { text: quote, .. }) = what;
        (!quote.trim().is_empty()).then_some(Citation {
            quote,
            comment,
            source,
        })
    }

    pub(super) fn cite(&mut self, citing: Citing) {
        let thread = ThreadId(citing.thread);
        if let Some(citation) = self.citation(citing) {
            self.with_thread(thread, |talk| talk.cite(citation));
        }
    }
}
