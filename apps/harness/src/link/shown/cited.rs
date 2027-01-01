#[cfg(test)]
mod tests;

use crate::link::around::cited::{Citation, Got, Topic};
use crate::link::change::{Row, Voice};
use crate::link::shown::{Beside, receipt};
use crate::thread::citation::{self, Source};
use crate::thread::topics::{self, Told, listed};
use crate::thread::transcript::{Content, Entry, Speaker, Text};
use crate::thread::{Thread, cited_message};

pub fn citation(id: u64, citation: &citation::Citation) -> Citation {
    Citation {
        id,
        source: citation.source.label(),
        is_code: matches!(citation.source, Source::Diff { .. }),
        quote: citation.quote.clone(),
        comment: citation.comment.clone(),
    }
}

fn got(got: topics::Got) -> Got {
    match got {
        topics::Got::Whole => Got::Whole,
        topics::Got::Text => Got::Text,
        topics::Got::Mention => Got::Mention,
        topics::Got::Counted => Got::Counted,
    }
}

fn topic(told: &Told) -> Topic {
    Topic {
        title: told.title.clone(),
        entries: listed(&told.ranges),
        is_one: matches!(told.ranges.as_slice(), [range] if range.from == range.to),
        got: got(told.got),
        text: told.text.clone(),
    }
}

pub fn context(entry: &Entry, thread: &Thread) -> Option<Row> {
    let Content::Text(text) = &entry.content else {
        return None;
    };
    if text.speaker != Speaker::Context {
        return None;
    }
    let told = thread.told_at(entry.key);
    (!told.is_empty()).then(|| Row::Context {
        line: text.text.clone(),
        topics: told.iter().map(topic).collect(),
    })
}

pub fn with_citations(text: &Text, beside: Beside) -> Beside {
    if beside.in_place.is_some() || text.speaker != Speaker::User {
        return beside;
    }
    let Some((citations, said)) = cited_message::parse(&text.text) else {
        return beside;
    };
    let cited = (0..).zip(&citations);
    let in_place = Row::Text {
        voice: Voice::User,
        text: said,
        images: beside.images,
        from: beside.from,
        cited: cited.map(|(at, cited)| citation(at, cited)).collect(),
        receipt: receipt(text),
        at: beside.at,
    };
    Beside {
        images: Vec::new(),
        from: None,
        in_place: Some(in_place),
        ..beside
    }
}
