use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::link::beside::console::{LogCitation, LogEntry};
use crate::server::manual::{Heard, TurnEnd};
use crate::thread::citation::Citation;
use crate::thread::cited_message;

const KEPT: usize = 200;

#[derive(Default)]
pub struct Log {
    entries: VecDeque<LogEntry>,
    last: u32,
}

pub fn ending(how: TurnEnd) -> &'static str {
    match how {
        TurnEnd::EndTurn => "Turn ended.",
        TurnEnd::MaxTokens => "Turn ended: token limit.",
        TurnEnd::MaxTurnRequests => "Turn ended: too many turns.",
        TurnEnd::Refusal => "Turn ended: refusal.",
        TurnEnd::Cancelled => "Stopped in Harness.",
        TurnEnd::SignIn => "Turn ended: sign-in error.",
        TurnEnd::Failed => "Turn ended: agent error.",
        TurnEnd::Crashed => "The session has crashed.",
        TurnEnd::Unknown => "Turn ended: unknown reason.",
    }
}

fn quoted(texts: &[String]) -> String {
    let texts = texts.iter().map(|text| format!("\u{201C}{text}\u{201D}"));
    texts.collect::<Vec<_>>().join(", ")
}

pub fn line_for(what: &Heard) -> String {
    match what {
        Heard::Message { .. } => "Message".to_string(),
        Heard::Answer { asked, choice } => format!("{asked} Answered \u{201C}{choice}\u{201D}."),
        Heard::Reply {
            asked,
            answers: Some(answers),
        } => format!("{asked} Answered {}.", quoted(answers)),
        Heard::Reply {
            asked,
            answers: None,
        } => format!("{asked} Declined to answer."),
        Heard::Option { name, value } => format!("{name} set to {value}."),
        Heard::Stop {} => "Stop was pressed.".to_string(),
        Heard::Ended { how } => ending(*how).to_string(),
    }
}

fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_millis() as u64)
}

fn entry(line: impl Into<String>) -> LogEntry {
    LogEntry {
        number: 0,
        at: now(),
        line: line.into(),
        citations: Vec::new(),
        text: String::new(),
        images: 0,
    }
}

fn cited(citation: Citation) -> LogCitation {
    LogCitation {
        from: citation.source.label(),
        quote: citation.quote,
        comment: citation.comment,
    }
}

fn message(text: &str, images: u32, steered: bool) -> LogEntry {
    let (citations, text) =
        cited_message::parse(text).unwrap_or_else(|| (Vec::new(), text.to_string()));
    let (line, text) = match (steered, text.is_empty()) {
        (false, _) => ("Message".to_string(), text),
        (true, false) => (format!("Steered: {text}"), String::new()),
        (true, true) => ("Steered".to_string(), text),
    };
    LogEntry {
        citations: citations.into_iter().map(cited).collect(),
        text,
        images,
        ..entry(line)
    }
}

impl Log {
    pub fn last(&self) -> u32 {
        self.last
    }

    pub fn all(&self) -> Vec<LogEntry> {
        self.entries.iter().cloned().collect()
    }

    pub fn note(&mut self, line: impl Into<String>) {
        self.add(entry(line));
    }

    pub fn hear(&mut self, what: &Heard) {
        self.add(match what {
            Heard::Message {
                text,
                images,
                steered,
            } => message(text, *images, *steered),
            _ => entry(line_for(what)),
        });
    }

    fn add(&mut self, entry: LogEntry) {
        if self.entries.len() == KEPT {
            self.entries.pop_front();
        }
        self.last += 1;
        self.entries.push_back(LogEntry {
            number: self.last,
            ..entry
        });
    }
}
