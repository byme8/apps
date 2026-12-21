use super::tool_call::ToolCall;
use crate::server::event::{Chunk, PlanStep, StopReason, ToolPatch};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    User,
    Agent,
    Thought,
    Note,
}

#[derive(Clone, Debug)]
pub struct Text {
    pub speaker: Speaker,
    pub message_id: Option<String>,
    pub text: String,
}

#[derive(Clone, Debug)]
pub enum Content {
    Text(Text),
    Tool(ToolCall),
    Plan(Vec<PlanStep>),
}

pub struct Entry {
    pub revision: u64,
    pub content: Content,
}

impl Entry {
    fn text(&self) -> Option<&Text> {
        match &self.content {
            Content::Text(text) => Some(text),
            Content::Tool(_) | Content::Plan(_) => None,
        }
    }

    fn is_from(&self, speaker: Speaker) -> bool {
        self.text().is_some_and(|text| text.speaker == speaker)
    }
}

#[derive(Default)]
pub struct Transcript {
    entries: Vec<Entry>,
    revision: u64,
}

impl Transcript {
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn tool_at(&self, id: &str) -> Option<usize> {
        self.entries
            .iter()
            .rposition(|entry| matches!(&entry.content, Content::Tool(tool) if tool.id == id))
    }

    pub fn say(&mut self, text: &str) {
        self.push_text(Speaker::User, None, text.to_string());
    }

    pub fn note(&mut self, text: impl Into<String>) {
        self.push_text(Speaker::Note, None, text.into());
    }

    pub fn withdraw(&mut self, text: &str) {
        let last = self.entries.last().and_then(Entry::text);
        if last.is_some_and(|last| last.speaker == Speaker::User && last.text == text) {
            self.entries.pop();
        }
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
            self.touch(at);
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
        let asked = |entry: &Entry| entry.is_from(Speaker::User);
        self.entries.iter().rposition(asked).unwrap_or(0)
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
            _ => self.push_text(speaker, chunk.message_id, chunk.text),
        }
    }

    fn touch(&mut self, at: usize) {
        self.revision += 1;
        self.entries[at].revision = self.revision;
    }

    fn push_text(&mut self, speaker: Speaker, message_id: Option<String>, text: String) {
        self.push(Content::Text(Text {
            speaker,
            message_id,
            text,
        }));
    }

    fn push(&mut self, content: Content) {
        self.revision += 1;
        self.entries.push(Entry {
            revision: self.revision,
            content,
        });
    }
}
