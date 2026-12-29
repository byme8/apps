use crate::link::around::together::Writer;
use crate::link::change::Row;
use crate::thread::Thread;
use crate::thread::transcript::{Speaker, Text};

pub fn writer(text: &Text, thread: &Thread) -> Option<Writer> {
    let sender = text.from.as_ref()?;
    let names = thread.names();
    Some(Writer {
        thread: sender.thread.0,
        title: names.sender(sender).to_string(),
        is_there: names.holds(sender.thread),
    })
}

pub fn notes(text: &Text) -> Option<Row> {
    let (line, notes) = text.text.split_once("\n\n")?;
    (text.speaker == Speaker::Notes).then(|| Row::Notes {
        line: line.to_string(),
        text: notes.to_string(),
    })
}

pub fn compaction(text: &Text) -> Option<Row> {
    let (line, summary) = match text.text.split_once("\n\n") {
        Some((line, summary)) => (line, Some(summary.to_string())),
        None => (text.text.as_str(), None),
    };
    (text.speaker == Speaker::Compaction).then(|| Row::Compaction {
        line: line.to_string(),
        summary,
    })
}
