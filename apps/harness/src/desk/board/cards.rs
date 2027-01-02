use crate::desk::talk::Talk;
use crate::store::record::Record;
use crate::store::standing::{Standing, WAS_CLOSED};
use crate::thread::ending::line_of;
use crate::thread::message::Message;

const UNKNOWN_AGENT: &str = "This version of Harness does not know the agent of this thread.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Column {
    Waiting,
    Working,
    NeedsYou,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    Permission,
    Question,
    Message,
    Result,
    Reply,
    Stopped,
    Failed,
}

impl Label {
    pub fn can_end(self) -> bool {
        matches!(
            self,
            Self::Result | Self::Reply | Self::Stopped | Self::Failed
        )
    }

    pub fn can_drop(self, record: &Record) -> bool {
        self.can_end() || self == Self::Question && record.standing == Standing::Question
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub column: Column,
    pub label: Option<Label>,
    pub line: String,
}

impl Card {
    fn in_column(column: Column, line: &str) -> Self {
        Self {
            column,
            label: None,
            line: line.to_string(),
        }
    }

    fn needs_you(label: Label, line: String) -> Self {
        Self {
            column: Column::NeedsYou,
            label: Some(label),
            line,
        }
    }
}

fn held<'a>(record: &'a Record, talk: Option<&'a Talk>) -> Option<&'a Message> {
    match talk {
        Some(talk) if talk.holds_message() => talk.thread.queue().messages().next(),
        Some(_) => None,
        None => record.unsent.queue.first(),
    }
}

fn failed(record: &Record, talk: Option<&Talk>, is_unknown: bool) -> Option<Card> {
    if record.standing == Standing::Failed {
        return Some(Card::needs_you(Label::Failed, record.line.clone()));
    }
    let waits = held(record, talk).is_some() || talk.is_some_and(Talk::has_to_send);
    if record.standing == Standing::Done || !waits {
        return None;
    }
    let why = talk.and_then(Talk::why_failed);
    let why = why.or_else(|| is_unknown.then(|| UNKNOWN_AGENT.to_string()));
    why.map(|why| Card::needs_you(Label::Failed, why))
}

fn resting(record: &Record) -> Card {
    let needs_you = |label| Card::needs_you(label, record.line.clone());
    let done = || Card::in_column(Column::Done, &record.line);
    match record.standing {
        Standing::Waiting => Card::in_column(Column::Waiting, &record.line),
        Standing::Working => Card::needs_you(Label::Stopped, WAS_CLOSED.to_string()),
        Standing::Question => needs_you(Label::Question),
        Standing::Result => needs_you(Label::Result),
        Standing::Failed => needs_you(Label::Failed),
        Standing::Reply | Standing::Stopped if !record.unseen => done(),
        Standing::Reply => needs_you(Label::Reply),
        Standing::Stopped => needs_you(Label::Stopped),
        Standing::Done => done(),
    }
}

pub fn card_of(record: &Record, talk: Option<&Talk>, is_unknown: bool) -> Option<Card> {
    if record.standing == Standing::Waiting {
        return Some(resting(record));
    }
    if !record.started {
        return None;
    }
    if let Some(asked) = talk.and_then(Talk::permission_asked) {
        return Some(Card::needs_you(Label::Permission, asked));
    }
    if let Some(asked) = talk.and_then(Talk::question_asked) {
        return Some(Card::needs_you(Label::Question, asked));
    }
    if talk.is_some_and(|talk| talk.thread.is_busy() || talk.sends_itself()) {
        return Some(Card::in_column(Column::Working, &record.line));
    }
    let held = || {
        if record.standing == Standing::Done {
            return None;
        }
        let message = held(record, talk)?;
        Some(Card::needs_you(Label::Message, line_of(&message.text)))
    };
    let card = failed(record, talk, is_unknown).or_else(held);
    Some(card.unwrap_or_else(|| resting(record)))
}
