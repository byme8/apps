pub mod changes;
mod entry;
pub mod kept;
pub mod notes;
pub mod page;
pub mod saving;

use std::sync::Arc;

use super::message::{MessageId, Outgoing};
use super::sub_agents::now;
use super::tool_call::ToolCall;
use super::tool_call::run::{RunState, WorkerRun};
use crate::server::event::{Chunk, PlanStep, ToolPatch, Update};
use changes::Changes;
pub use entry::{Content, Delivery, Entry, Speaker, Text};
use saving::Ledger;

#[derive(Default)]
pub struct Transcript {
    harness: Arc<str>,
    entries: Vec<Entry>,
    aside: Vec<Entry>,
    last: u64,
    unmeasured: Option<notes::Compacted>,
    changes: Changes,
    ledger: Ledger,
}

fn find(entries: &[Entry], key: u64) -> Result<usize, usize> {
    entries.binary_search_by_key(&key, |entry| entry.key)
}

impl Transcript {
    pub fn speak_for(&mut self, harness: &Arc<str>) {
        self.harness = harness.clone();
        if harness.is_empty() {
            return;
        }
        let unnamed = self.entries.iter_mut().chain(&mut self.aside);
        for entry in unnamed.filter(|entry| entry.harness.is_empty()) {
            entry.harness = harness.clone();
            entry.revision = self.changes.note(entry.key);
            self.ledger.touched(entry.key);
        }
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn changes(&self) -> &Changes {
        &self.changes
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
            Update::Read { message } => self.read(message),
            Update::Compacted {
                id,
                automatic,
                before,
            } => self.compacted(id, automatic, before),
            Update::Summary { id, text } => self.summarised(&id, &text),
            other => {
                if let Update::Usage(usage) = &other {
                    self.shrank(usage);
                }
                return Some(other);
            }
        }
        None
    }

    pub fn ask(&mut self, text: String) {
        self.push(Content::Text(Text::new(Speaker::User, None, text)));
    }

    pub fn say(&mut self, outgoing: &Outgoing, delivery: Delivery) {
        let Outgoing {
            id, uuid, message, ..
        } = outgoing;
        self.push(Content::Text(Text {
            sent: Some(*id),
            uuid: Some(uuid.clone()),
            delivery,
            is_steered: delivery == Delivery::Steered,
            files: message.images.clone(),
            from: message.from.clone(),
            ..Text::new(Speaker::User, None, message.text.clone())
        }));
    }

    pub fn withdraw(&mut self, id: MessageId) -> Option<Entry> {
        let at = self.said_at(id)?;
        let entry = self.entries.remove(at);
        self.changes.note(entry.key);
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

    pub fn worker_run(&self, id: &str) -> Option<&WorkerRun> {
        match &self.entries[self.tool_at(id)?].content {
            Content::Tool(tool) => tool.run.as_deref(),
            Content::Text(_) | Content::Plan(_) | Content::Page(_) => None,
        }
    }

    pub fn end_run(&mut self, id: &str, state: RunState) {
        let Some(at) = self.tool_at(id) else {
            return;
        };
        if let Content::Tool(tool) = &mut self.entries[at].content
            && tool.run.as_mut().is_some_and(|run| run.close(state))
        {
            self.touch(at);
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
            Content::Text(_) | Content::Plan(_) | Content::Page(_) => false,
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
        let entry = &mut self.entries[at];
        entry.revision = self.changes.note(entry.key);
    }

    fn touch(&mut self, at: usize) {
        self.redraw(at);
        self.ledger.touched(self.entries[at].key);
    }

    fn entry(&self, key: u64, content: Content) -> Entry {
        Entry {
            key,
            revision: self.changes.revision(),
            harness: self.harness.clone(),
            at: Some(now()),
            content,
            saved: None,
        }
    }

    fn push(&mut self, content: Content) {
        let key = self.reserve();
        self.changes.note(key);
        self.entries.push(self.entry(key, content));
        self.ledger.touched(key);
    }
}
