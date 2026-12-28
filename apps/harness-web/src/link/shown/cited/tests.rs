use std::collections::BTreeMap;
use std::path::Path;

use crate::link::around::cited::{Got, Topic};
use crate::link::change::{Row, Voice};
use crate::link::shown::{beside_text, row};
use crate::pages::pictures::Pictures;
use crate::thread::topics::{self, Range, Told};
use crate::thread::transcript::kept::Kept;
use crate::thread::transcript::{Content, Entry, Speaker, Text};
use crate::thread::{Thread, ThreadId};

const LINE: &str = "Sent 88 earlier entries of this conversation to Other agent.";

fn rows(texts: [(Speaker, &str); 2], told: BTreeMap<u64, Vec<Told>>) -> Vec<Row> {
    let entries = (1..).zip(texts).map(|(at, (speaker, text))| {
        let text = Text::new(speaker, None, text.to_string());
        Entry::kept(at, "fake", Content::Text(text))
    });
    let mut thread = Thread::new(ThreadId(1));
    thread.show(Kept {
        entries: entries.collect(),
        told,
        ..Kept::default()
    });
    let pictures = Pictures::in_data("", Path::new(""));
    let entries = thread.transcript().entries().iter();
    let rows = entries.map(|entry| {
        let Content::Text(text) = &entry.content else {
            panic!("a text");
        };
        row(
            &entry.content,
            beside_text(text, entry, (&thread, &pictures)),
        )
    });
    rows.collect()
}

fn told(from: u64, to: u64, got: topics::Got) -> Told {
    Told {
        title: "The list".to_string(),
        ranges: vec![Range { from, to }],
        got,
        text: "It jumps.".to_string(),
    }
}

#[test]
fn a_note_opens_to_the_topics_the_agent_got() {
    let topics = vec![
        told(1, 88, topics::Got::Text),
        told(90, 90, topics::Got::Whole),
    ];
    let texts = [(Speaker::User, "go"), (Speaker::Context, LINE)];
    let rows = rows(texts, BTreeMap::from([(1, topics.clone()), (2, topics)]));
    assert!(matches!(&rows[0], Row::Text { text, .. } if text == "go"));
    let Row::Context { line, topics } = &rows[1] else {
        panic!("a note that opens");
    };
    let topic = |entries: &str, is_one, got| Topic {
        title: "The list".to_string(),
        entries: entries.to_string(),
        is_one,
        got,
        text: "It jumps.".to_string(),
    };
    assert_eq!(line, LINE);
    let expected = [
        topic("1 to 88", false, Got::Text),
        topic("90", true, Got::Whole),
    ];
    assert_eq!(topics[..], expected);
}

#[test]
fn a_note_without_topics_is_plain() {
    let texts = [(Speaker::Note, "Stopped."), (Speaker::Context, LINE)];
    let rows = rows(texts, BTreeMap::new());
    let is_note = |row: &Row| {
        matches!(
            row,
            Row::Text {
                voice: Voice::Note,
                ..
            }
        )
    };
    assert!(rows.iter().all(is_note));
}

#[test]
fn only_a_message_is_taken_apart_and_an_escaped_one_loses_its_mark() {
    let cited = "**Citation 1**, from your reply:\n\n> Rows\n\nWhy?";
    let escaped = format!("\\{cited}");
    let shown = |row: &Row| match row {
        Row::Text { text, cited, .. } => (text.clone(), cited.len()),
        _ => panic!("a text"),
    };
    let rows_of = |texts| {
        let rows = rows(texts, BTreeMap::new());
        rows.iter().map(shown).collect::<Vec<_>>()
    };
    let texts = [(Speaker::User, cited), (Speaker::Agent, cited)];
    assert_eq!(rows_of(texts), [(String::new(), 1), (cited.to_string(), 0)]);
    let texts = [(Speaker::User, escaped.as_str()), (Speaker::Agent, "")];
    assert_eq!(rows_of(texts)[0], (cited.to_string(), 0));
}
