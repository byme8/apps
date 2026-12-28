use rust_database::{Result, Row, Snapshot};

use super::content::{Body, StoredContent, StoredSender, StoredSpeaker, StoredToolBody};
use super::convert::into_each;
use super::entities::{Piece, SentPicture, StoredEntry};
use super::writes::Writes;
use super::{
    Open, Save, all, entry_at, first, pictures_of, pieces_of, sessions, sub_agents, topics,
};
use crate::server::event::PlanStep;
use crate::store::list::write::count;
use crate::thread::message::ImageFile;
use crate::thread::tool_call::ToolCall;
use crate::thread::transcript::Speaker;
use crate::thread::transcript::page::Page;
use crate::thread::transcript::saving::{Change, Changed, Grown, UserMessage};

const PIECE: usize = 512 * 1024;
const INLINE: usize = 64 * 1024;
const LONGEST_ID: usize = 4 * 1024;
const LONGEST_TITLE: usize = 64 * 1024;

pub fn write(open: &Open, save: &Save) -> Result<()> {
    let view = &open.view()?;
    let thread = save.thread.0;
    let mut saving = Saving {
        view,
        thread,
        harness: "",
        writes: Writes::new(thread),
    };
    for change in &save.collected.entries {
        saving.harness = &change.harness;
        saving.entry(change)?;
    }
    for position in &save.collected.withdrawn {
        saving.withdraw(*position)?;
    }
    sessions::write(view, &mut saving.writes, thread, &save.sessions)?;
    topics::write(view, &mut saving.writes, save)?;
    for run in &save.sub_agents {
        sub_agents::write(view, &mut saving.writes, thread, run)?;
    }
    count(view, &mut saving.writes, save)?;
    saving.writes.commit(open)
}

struct Saving<'a> {
    view: &'a Snapshot,
    thread: u64,
    harness: &'a str,
    writes: Writes,
}

pub fn clipped(text: &str, longest: usize) -> String {
    text[..text.floor_char_boundary(longest)].to_string()
}

pub fn cut(text: &str) -> Vec<(usize, &str)> {
    let mut cuts = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let end = text.floor_char_boundary(start + PIECE);
        cuts.push((start, &text[start..end]));
        start = end;
    }
    cuts
}

pub(super) fn stored_speaker(speaker: Speaker) -> Result<StoredSpeaker> {
    match speaker {
        Speaker::Agent => Ok(StoredSpeaker::Agent),
        Speaker::Thought => Ok(StoredSpeaker::Thought),
        Speaker::Note => Ok(StoredSpeaker::Note),
        Speaker::Break => Ok(StoredSpeaker::Break),
        Speaker::Context => Ok(StoredSpeaker::Context),
        Speaker::Notes => Ok(StoredSpeaker::Notes),
        Speaker::User => Err("a message of the user does not grow".into()),
    }
}

pub(super) fn stored_tool(tool: &ToolCall, body: Body) -> StoredContent {
    StoredContent::Tool {
        id: clipped(&tool.id, LONGEST_ID),
        title: clipped(&tool.title, LONGEST_TITLE),
        kind: tool.kind.into(),
        progress: tool.progress().into(),
        body,
        thread: tool.thread.map(|thread| thread.0),
    }
}

pub(super) fn stored_page(page: &Page) -> StoredContent {
    StoredContent::Page {
        title: clipped(&page.title, LONGEST_TITLE),
        height: page.height,
        source: page.source.clone(),
    }
}

impl Saving<'_> {
    fn entry(&mut self, change: &Change) -> Result<()> {
        let position = change.position;
        let found = first(self.view, &entry_at(self.thread, position))?;
        match &change.content {
            Changed::User(message) => self.message(position, found, message),
            Changed::Grown(grown) => self.grown(position, found, grown)?,
            Changed::Tool(tool) => self.tool(position, found, tool)?,
            Changed::Plan(steps) => self.plan(position, found, steps)?,
            Changed::Page(page) => self.head(position, found, stored_page(page)),
        }
        Ok(())
    }

    fn plan(
        &mut self,
        position: u64,
        found: Option<Row<StoredEntry>>,
        steps: &[PlanStep],
    ) -> Result<()> {
        let old = all(self.view, pieces_of(self.thread, position))?;
        let before = old.iter().map(|row| row.value.generation).max();
        self.writes.delete_all(old);
        let text = serde_json::to_string(steps)?;
        let steps = if text.len() <= INLINE {
            into_each(steps.to_vec())
        } else {
            let generation = before.map_or(0, |generation| generation + 1);
            self.pieces(position, generation, 0, &text);
            Vec::new()
        };
        self.head(position, found, StoredContent::Plan(steps));
        Ok(())
    }

    fn head(&mut self, position: u64, found: Option<Row<StoredEntry>>, content: StoredContent) {
        let known = found.as_ref().map(|row| row.value.harness.as_str());
        let harness = known
            .filter(|harness| !harness.is_empty())
            .unwrap_or(self.harness);
        let entry = StoredEntry {
            thread: self.thread,
            position,
            harness: harness.to_string(),
            content,
        };
        self.writes.put(found, entry);
    }

    fn pieces(&mut self, position: u64, generation: u32, from: usize, text: &str) {
        for (start, piece) in cut(text) {
            self.writes.create(Piece {
                thread: self.thread,
                entry: position,
                generation,
                start: (from + start) as u64,
                text: piece.to_string(),
            });
        }
    }

    fn pictures(&mut self, position: u64, files: &[ImageFile]) {
        for (number, file) in files.iter().enumerate() {
            self.writes.create(SentPicture {
                thread: self.thread,
                entry: position,
                number: number as u32,
                file: file.0.clone(),
            });
        }
    }

    fn message(&mut self, position: u64, found: Option<Row<StoredEntry>>, message: &UserMessage) {
        if found.is_none() {
            self.pieces(position, 0, 0, &message.text);
            self.pictures(position, &message.files);
        }
        let content = StoredContent::User {
            delivery: message.delivery.into(),
            message: message.uuid.clone(),
            is_steered: message.is_steered,
            from: message.from.clone().map(StoredSender::from),
        };
        self.head(position, found, content);
    }

    fn grown(
        &mut self,
        position: u64,
        found: Option<Row<StoredEntry>>,
        grown: &Grown,
    ) -> Result<()> {
        if found.is_none() {
            if grown.from > 0 {
                return Ok(());
            }
            let id = grown.message_id.as_ref();
            let content = StoredContent::Said {
                by: stored_speaker(grown.speaker)?,
                message_id: id.map(|id| clipped(id, LONGEST_ID)),
            };
            self.head(position, found, content);
            if grown.speaker == Speaker::Break {
                sessions::drop_others(self.view, &mut self.writes, self.thread, self.harness)?;
            }
        }
        self.pieces(position, 0, grown.from, &grown.text);
        Ok(())
    }

    fn tool(
        &mut self,
        position: u64,
        found: Option<Row<StoredEntry>>,
        tool: &ToolCall,
    ) -> Result<()> {
        let before = match found.as_ref().map(|row| &row.value.content) {
            Some(StoredContent::Tool {
                body: Body::Pieces { generation },
                ..
            }) => Some(*generation),
            _ => None,
        };
        if before.is_some() {
            let old = all(self.view, pieces_of(self.thread, position))?;
            self.writes.delete_all(old);
        }
        let body = StoredToolBody::from(tool);
        let text = serde_json::to_string(&body)?;
        let body = if text.len() <= INLINE {
            Body::Inline(body)
        } else {
            let generation = before.map_or(0, |generation| generation + 1);
            self.pieces(position, generation, 0, &text);
            Body::Pieces { generation }
        };
        if !tool.images.is_empty()
            && first(self.view, &pictures_of(self.thread, position))?.is_none()
        {
            self.pictures(position, &tool.images);
        }
        self.head(position, found, stored_tool(tool, body));
        Ok(())
    }

    fn withdraw(&mut self, position: u64) -> Result<()> {
        let (view, thread) = (self.view, self.thread);
        self.writes
            .delete_all(all(view, entry_at(thread, position))?);
        self.writes
            .delete_all(all(view, pieces_of(thread, position))?);
        self.writes
            .delete_all(all(view, pictures_of(thread, position))?);
        topics::withdraw(view, &mut self.writes, thread, position)
    }
}
