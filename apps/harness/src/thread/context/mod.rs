pub mod apparatus;
mod brief_back;
mod compose;
mod cut;
pub mod from_agent;
pub mod group_notes;
pub mod look;
pub mod note;
mod older;
pub mod promised;
pub mod symbols;
pub mod task;
pub mod text;
pub mod told;
pub mod told_tasks;

use super::Thread;
use super::session::SessionState;
use super::topics::{Told, Topic};
use super::transcript::notes::REFUSED;
use super::transcript::{Content, Delivery, Entry, Speaker, Transcript};
use crate::harness::names::Names;
use crate::server::event::ToolKind;
use note::Why;
use text::Frame;

pub const LIMIT: usize = 64_000;

pub struct Earlier<'a> {
    pub entries: &'a [Entry],
    pub names: &'a Names,
    pub after: u64,
    pub before: u64,
    pub knows: Option<&'a str>,
    pub is_back: bool,
}

#[derive(Clone, Debug)]
pub struct Context {
    pub text: String,
    pub entries: usize,
    pub left_out: usize,
    pub told: Vec<Told>,
    pub why: Option<Why>,
}

pub(in crate::thread) fn is_told(entry: &Entry) -> bool {
    match &entry.content {
        Content::Text(text) => match text.speaker {
            Speaker::User => text.delivery == Delivery::Delivered,
            Speaker::Agent => true,
            Speaker::Thought
            | Speaker::Note
            | Speaker::Context
            | Speaker::Notes
            | Speaker::Break
            | Speaker::Fork
            | Speaker::Compaction => false,
        },
        Content::Tool(tool) => tool.kind != ToolKind::LookUp,
        Content::Page(_) => true,
        Content::Plan(_) => false,
    }
}

fn is_refusal(entry: &Entry) -> bool {
    matches!(&entry.content, Content::Text(text)
        if text.speaker == Speaker::Note && text.text == REFUSED)
}

impl<'a> Earlier<'a> {
    pub(super) fn frame(&self) -> Frame<'a> {
        Frame {
            names: self.names,
            is_back: self.is_back,
        }
    }

    pub(super) fn told(&self) -> Vec<&'a Entry> {
        let mut told = Vec::new();
        let mut turn = 0;
        for entry in self.entries {
            if entry.key <= self.after || entry.key >= self.before {
                continue;
            }
            if entry.opens_turn() {
                turn = told.len();
            }
            if is_refusal(entry) {
                told.truncate(turn);
            } else if is_told(entry) && self.knows != Some(&*entry.harness) {
                told.push(entry);
            }
        }
        told
    }
}

pub fn whole(told: &[&Entry], frame: Frame) -> Option<Context> {
    Some(Context {
        text: cut::whole(told, frame)?,
        entries: told.len(),
        left_out: 0,
        told: Vec::new(),
        why: None,
    })
}

pub fn cut_short(told: &[&Entry], frame: Frame, why: Option<Why>) -> Context {
    let (text, left_out) = cut::cut(told, frame);
    Context {
        text,
        entries: told.len(),
        left_out,
        told: Vec::new(),
        why,
    }
}

pub fn compacted(told: &[&Entry], topics: &[Topic], after: u64, frame: Frame) -> Context {
    let missed = topics.iter().filter(|topic| topic.reach() > after);
    let missed: Vec<Topic> = missed.cloned().collect();
    compose::compose(told, &missed, frame).unwrap_or_else(|| cut_short(told, frame, None))
}

impl Transcript {
    pub fn missed(&self, session: &SessionState) -> u64 {
        session.seen.max(self.last_break())
    }
}

impl Thread {
    pub(super) fn earlier(&self) -> Option<Earlier<'_>> {
        let session = self.session.as_ref()?;
        let sent = self.sent.as_ref();
        let before = sent.and_then(|sent| self.transcript.key_of(sent.outgoing.id));
        let is_back = session.seen > 0;
        Some(Earlier {
            entries: self.transcript.entries(),
            names: &self.names,
            after: self.transcript.missed(session),
            before: before.unwrap_or(u64::MAX),
            knows: is_back.then_some(&*self.harness),
            is_back,
        })
    }

    pub(super) fn is_context_due(&self) -> bool {
        self.earlier()
            .is_some_and(|earlier| !earlier.told().is_empty())
    }
}
