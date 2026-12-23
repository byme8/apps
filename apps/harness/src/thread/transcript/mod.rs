mod entry;
pub mod kept;
pub mod saving;

use super::message::{ImageFile, MessageId, Outgoing, Picture};
use super::tool_call::ToolCall;
use crate::server::event::{Chunk, PlanStep, StopReason, ToolPatch, Update};
pub use entry::{Content, Delivery, Entry, Pictures, Speaker, Text};
use saving::Ledger;

#[derive(Default)]
pub struct Transcript {
    entries: Vec<Entry>,
    aside: Vec<Entry>,
    last: u64,
    revision: u64,
    ledger: Ledger,
}

fn find(entries: &[Entry], key: u64) -> Result<usize, usize> {
    entries.binary_search_by_key(&key, |entry| entry.key)
}

impl Transcript {
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn last(&self) -> u64 {
        self.last
    }

    pub fn tool_at(&self, id: &str) -> Option<usize> {
        self.entries
            .iter()
            .rposition(|entry| matches!(&entry.content, Content::Tool(tool) if tool.id == id))
    }

    pub fn take(&mut self, update: Update) -> Option<Update> {
        match update {
            Update::Text(chunk) => self.join(Speaker::Agent, chunk),
            Update::Thought(chunk) => self.join(Speaker::Thought, chunk),
            Update::Tool(patch) => self.tool(patch),
            Update::Plan(steps) => self.plan(steps),
            other => return Some(other),
        }
        None
    }

    pub fn say(&mut self, outgoing: &Outgoing, delivery: Delivery) {
        let Outgoing { id, uuid, message } = outgoing;
        self.push(Content::Text(Text {
            sent: Some(*id),
            uuid: Some(uuid.clone()),
            delivery,
            is_steered: delivery == Delivery::Steered,
            files: message.images.clone(),
            ..Text::new(Speaker::User, None, message.text.clone())
        }));
    }

    pub fn start_reading(&mut self, key: u64) -> Option<Vec<ImageFile>> {
        let at = find(&self.entries, key).ok()?;
        let text = self.entries[at].text_mut()?;
        let is_unread = matches!(text.pictures, Pictures::Unread) && !text.files.is_empty();
        is_unread.then(|| {
            text.pictures = Pictures::Reading;
            text.files.clone()
        })
    }

    pub fn illustrate(&mut self, key: u64, pictures: Vec<Option<Picture>>) {
        if let Ok(at) = find(&self.entries, key)
            && let Some(text) = self.entries[at].text_mut()
        {
            text.pictures = Pictures::Read(pictures);
            self.redraw(at);
        }
    }

    pub fn note(&mut self, text: impl Into<String>) {
        self.push(Content::Text(Text::new(Speaker::Note, None, text.into())));
    }

    pub fn has_nothing_but(&self, held: Option<MessageId>) -> bool {
        let is_held =
            |entry: &Entry| held.is_some() && entry.text().is_some_and(|text| text.sent == held);
        self.entries.iter().all(is_held)
    }

    pub fn note_before(&mut self, held: Option<MessageId>, note: String) {
        let held = held.and_then(|id| self.withdraw(id));
        self.note(note);
        if let Some(held) = held {
            self.push(held.content);
        }
    }

    pub fn withdraw(&mut self, id: MessageId) -> Option<Entry> {
        let at = self.said_at(id)?;
        let entry = self.entries.remove(at);
        self.ledger.withdrawn(&entry);
        Some(entry)
    }

    fn said_at(&self, id: MessageId) -> Option<usize> {
        self.entries
            .iter()
            .rposition(|entry| entry.text().is_some_and(|text| text.sent == Some(id)))
    }

    pub fn tool(&mut self, patch: ToolPatch) {
        let at = self.tool_at(&patch.id);
        match at.map(|at| (at, &mut self.entries[at].content)) {
            Some((at, Content::Tool(tool))) => {
                tool.merge(patch);
                self.touch(at);
            }
            _ => self.push(Content::Tool(ToolCall::new(patch))),
        }
    }

    pub fn touch_tool(&mut self, id: &str) {
        if let Some(at) = self.tool_at(id) {
            self.redraw(at);
        }
    }

    pub fn cancel_tool(&mut self, id: &str) {
        if let Some(at) = self.tool_at(id) {
            self.cancel_at(at);
            self.touch(at);
        }
    }

    pub fn cancel_turn(&mut self) {
        for at in self.turn_start()..self.entries.len() {
            if self.cancel_at(at) {
                self.touch(at);
            }
        }
    }

    fn cancel_at(&mut self, at: usize) -> bool {
        match &mut self.entries[at].content {
            Content::Tool(tool) => tool.cancel(),
            Content::Text(_) | Content::Plan(_) => false,
        }
    }

    fn turn_start(&self) -> usize {
        self.entries
            .iter()
            .rposition(Entry::opens_turn)
            .unwrap_or(0)
    }

    pub fn plan(&mut self, steps: Vec<PlanStep>) {
        let turn = self.turn_start();
        let shown = self.entries[turn..]
            .iter()
            .position(|entry| matches!(entry.content, Content::Plan(_)));
        match shown {
            Some(after) => {
                self.entries[turn + after].content = Content::Plan(steps);
                self.touch(turn + after);
            }
            None if steps.is_empty() => {}
            None => self.push(Content::Plan(steps)),
        }
    }

    pub fn end_turn(&mut self, reason: StopReason) {
        let note = match reason {
            StopReason::EndTurn => return,
            StopReason::Cancelled => "Stopped",
            StopReason::MaxTokens => "The reply ended at the token limit.",
            StopReason::MaxTurnRequests => {
                "The turn ended at the limit of requests to the model in one turn."
            }
            StopReason::Refusal => {
                "The agent refused to continue. Your last message and this reply are left out of the next turn."
            }
            StopReason::Unknown => "The turn ended for a reason this version does not know.",
        };
        self.note(note);
    }

    pub fn join(&mut self, speaker: Speaker, chunk: Chunk) {
        let joined = match &chunk.message_id {
            Some(_) => self
                .entries
                .iter()
                .rposition(|entry| entry.is_from(speaker)),
            None => self.entries.len().checked_sub(1),
        };
        let joined = joined.filter(|&at| {
            self.entries[at].text().is_some_and(|text| {
                text.speaker == speaker
                    && (chunk.message_id.is_none() || text.message_id == chunk.message_id)
            })
        });
        match joined.map(|at| (at, &mut self.entries[at].content)) {
            Some((at, Content::Text(text))) => {
                text.text.push_str(&chunk.text);
                self.touch(at);
            }
            _ if chunk.text.is_empty() => {}
            _ => self.push(Content::Text(Text::new(
                speaker,
                chunk.message_id,
                chunk.text,
            ))),
        }
    }

    fn redraw(&mut self, at: usize) {
        self.revision += 1;
        self.entries[at].revision = self.revision;
    }

    fn touch(&mut self, at: usize) {
        self.redraw(at);
        self.ledger.touched(self.entries[at].key);
    }

    fn push(&mut self, content: Content) {
        self.last += 1;
        self.revision += 1;
        self.entries.push(Entry {
            key: self.last,
            revision: self.revision,
            content,
            saved: None,
        });
        self.ledger.touched(self.last);
    }
}
