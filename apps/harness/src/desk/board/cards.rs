use crate::desk::talk::Talk;
use crate::store::record::Record;
use crate::store::standing::{PlacedBy, Standing, WAS_CLOSED};
use crate::thread::ending::line_of;
use crate::thread::message::Message;

pub const UNKNOWN_AGENT: &str = "This version of Harness does not know the agent of this thread.";
const PARKED: &str = "You parked it";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Column {
    Ready,
    Working,
    NeedsYou,
    Parked,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    Permission,
    Question,
    Message,
    Failed,
    Decide,
    Check,
    Reply,
    Stopped,
    Waiting,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub column: Column,
    pub label: Option<Label>,
    pub line: String,
    pub can_move: bool,
    pub is_sorting: bool,
}

impl Card {
    fn in_column(column: Column, line: &str) -> Self {
        Self {
            column,
            label: None,
            line: line.to_string(),
            can_move: false,
            is_sorting: false,
        }
    }

    pub fn kept_at_work(self, line: &str) -> Self {
        if matches!(self.label, Some(Label::Permission | Label::Question)) {
            return self;
        }
        Self::in_column(Column::Working, line)
    }

    pub fn being_sorted(self) -> Self {
        if self.label != Some(Label::Reply) {
            return self;
        }
        Self {
            column: Column::Working,
            label: None,
            is_sorting: true,
            ..self
        }
    }

    pub fn works(&self) -> bool {
        self.column == Column::Working && !self.is_sorting
    }

    fn needs_you(label: Label, line: String) -> Self {
        Self {
            column: Column::NeedsYou,
            label: Some(label),
            line,
            can_move: false,
            is_sorting: false,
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

fn why_unsent(talk: Option<&Talk>, is_unknown: bool) -> Option<String> {
    let why = talk.and_then(Talk::why_failed);
    why.or_else(|| is_unknown.then(|| UNKNOWN_AGENT.to_string()))
}

fn parked(record: &Record) -> Card {
    let line = match (record.placing.placed_by, &*record.line) {
        (Some(PlacedBy::User), "") => PARKED.to_string(),
        (Some(PlacedBy::User), line) => format!("{PARKED}. {line}"),
        (_, line) => line.to_string(),
    };
    Card::in_column(Column::Parked, &line)
}

fn resting(record: &Record) -> Card {
    let needs_you = |label| Card::needs_you(label, record.line.clone());
    let in_column = |column| Card::in_column(column, &record.line);
    match record.standing {
        Standing::Waiting => Card {
            label: Some(Label::Waiting),
            ..in_column(Column::Parked)
        },
        Standing::Working => Card::in_column(Column::Ready, WAS_CLOSED),
        Standing::Ready => in_column(Column::Ready),
        Standing::Reply => needs_you(Label::Reply),
        Standing::Decide => needs_you(Label::Decide),
        Standing::Check => needs_you(Label::Check),
        Standing::Stopped => needs_you(Label::Stopped),
        Standing::Failed => needs_you(Label::Failed),
        Standing::Parked => parked(record),
        Standing::Done => in_column(Column::Done),
    }
}

pub fn card_of(record: &Record, talk: Option<&Talk>, is_unknown: bool) -> Option<Card> {
    if record.standing == Standing::Waiting && talk.is_none_or(Talk::is_waiting) {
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
    let message = held(record, talk);
    if message.is_none() && !talk.is_some_and(Talk::has_to_send) {
        return Some(Card {
            can_move: true,
            ..resting(record)
        });
    }
    if record.standing == Standing::Failed {
        return Some(resting(record));
    }
    if let Some(why) = why_unsent(talk, is_unknown) {
        return Some(Card::needs_you(Label::Failed, why));
    }
    Some(message.map_or_else(
        || resting(record),
        |message| Card::needs_you(Label::Message, line_of(&message.text)),
    ))
}
