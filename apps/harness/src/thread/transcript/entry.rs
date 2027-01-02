use std::sync::Arc;

use super::page::Page;
use crate::server::event::PlanStep;
use crate::thread::message::{How, ImageFile, MessageId, Outgoing, Sender};
use crate::thread::tool_call::ToolCall;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    User,
    Agent,
    Thought,
    Note,
    Context,
    Notes,
    Break,
    Fork,
    Compaction,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Delivery {
    Waiting,
    Steered,
    #[default]
    Delivered,
}

#[derive(Clone, Debug)]
pub struct Text {
    pub speaker: Speaker,
    pub message_id: Option<String>,
    pub sent: Option<MessageId>,
    pub uuid: Option<String>,
    pub delivery: Delivery,
    pub is_steered: bool,
    pub is_read: bool,
    pub text: String,
    pub files: Vec<ImageFile>,
    pub from: Option<Sender>,
    pub how: Option<How>,
}

impl Text {
    pub fn new(speaker: Speaker, message_id: Option<String>, text: String) -> Self {
        Self {
            speaker,
            message_id,
            sent: None,
            uuid: None,
            delivery: Delivery::default(),
            is_steered: false,
            is_read: false,
            text,
            files: Vec::new(),
            from: None,
            how: None,
        }
    }

    pub(super) fn said(outgoing: &Outgoing, delivery: Delivery) -> Self {
        let Outgoing {
            id, uuid, message, ..
        } = outgoing;
        Self {
            sent: Some(*id),
            uuid: Some(uuid.clone()),
            delivery,
            is_steered: delivery == Delivery::Steered,
            files: message.images.clone(),
            from: message.from.clone(),
            how: message.how,
            ..Self::new(Speaker::User, None, message.text.clone())
        }
    }
}

#[derive(Clone, Debug)]
pub enum Content {
    Text(Text),
    Tool(ToolCall),
    Plan(Vec<PlanStep>),
    Page(Page),
}

pub struct Entry {
    pub key: u64,
    pub revision: u64,
    pub harness: Arc<str>,
    pub at: Option<u64>,
    pub content: Content,
    pub(super) saved: Option<usize>,
}

impl Entry {
    pub fn kept(position: u64, harness: &str, content: Content) -> Self {
        let mut entry = Self {
            key: position,
            revision: 0,
            harness: harness.into(),
            at: None,
            content,
            saved: None,
        };
        entry.saved = Some(entry.length());
        entry
    }

    pub fn posted(mut self, at: Option<u64>) -> Self {
        self.at = at;
        self
    }

    pub fn grow(&mut self, more: &str) {
        if let Content::Text(text) = &mut self.content {
            text.text.push_str(more);
        }
        self.saved = Some(self.length());
    }

    pub(super) fn rewritten(&mut self) {
        self.saved = self.saved.map(|_| 0);
    }

    pub(super) fn length(&self) -> usize {
        self.text().map_or(0, |text| text.text.len())
    }

    pub fn text(&self) -> Option<&Text> {
        match &self.content {
            Content::Text(text) => Some(text),
            Content::Tool(_) | Content::Plan(_) | Content::Page(_) => None,
        }
    }

    pub(super) fn text_mut(&mut self) -> Option<&mut Text> {
        match &mut self.content {
            Content::Text(text) => Some(text),
            Content::Tool(_) | Content::Plan(_) | Content::Page(_) => None,
        }
    }

    pub(super) fn is_from(&self, speaker: Speaker) -> bool {
        self.text().is_some_and(|text| text.speaker == speaker)
    }

    pub(super) fn delivery(&self) -> Delivery {
        self.text()
            .map_or(Delivery::Delivered, |text| text.delivery)
    }

    pub(in crate::thread) fn opens_turn(&self) -> bool {
        self.text()
            .is_some_and(|text| text.speaker == Speaker::User && !text.is_steered)
    }
}
