use std::collections::HashMap;

use rust_database::{Query, Result, Snapshot};

use super::content::{Body, StoredContent, StoredToolBody};
use super::convert::{into_each, parted};
use super::entities::{Piece, SentPicture, StoredEntry};
use super::{Save, all, sessions, sub_agents, topics};
use crate::server::event::ToolPatch;
use crate::store::list::entities::StoredThread;
use crate::store::list::write::{Found, row};
use crate::store::pins;
use crate::thread::ThreadId;
use crate::thread::message::{ImageFile, Sender};
use crate::thread::tool_call::ToolCall;
use crate::thread::transcript::kept::Kept;
use crate::thread::transcript::page::Page;
use crate::thread::transcript::saving::Changed;
use crate::thread::transcript::{Content, Entry, Speaker, Text};

pub fn read(view: &Snapshot, thread: u64) -> Result<Kept> {
    let found: Found<StoredThread> = row(view, thread)?;
    Ok(Kept {
        last: found.map_or(0, |(_, row)| row.last),
        entries: entries(view, thread)?,
        sessions: sessions::read(view, thread)?,
        topics: topics::read(view, thread)?,
        told: topics::read_told(view, thread)?,
        pins: pins::read(view, thread)?,
        offer: None,
        sub_agents: sub_agents::read(view, thread)?,
    })
}

fn entries(view: &Snapshot, thread: u64) -> Result<Vec<Entry>> {
    let heads = Query::<StoredEntry>::range::<u64>("by_position", thread, ..);
    let heads = all(view, heads)?;
    let mut pieces: HashMap<u64, Vec<Piece>> = HashMap::new();
    let written = Query::<Piece>::range::<u64>("by_entry", thread, ..);
    for row in all(view, written)? {
        pieces.entry(row.value.entry).or_default().push(row.value);
    }
    let mut pictures: HashMap<u64, Vec<SentPicture>> = HashMap::new();
    let shown = Query::<SentPicture>::range::<u64>("by_entry", thread, ..);
    for row in all(view, shown)? {
        pictures.entry(row.value.entry).or_default().push(row.value);
    }
    let mut entries = Vec::with_capacity(heads.len());
    for row in heads {
        let position = row.value.position;
        let written = pieces.remove(&position).unwrap_or_default();
        let shown = pictures.remove(&position).unwrap_or_default();
        let content = content(position, row.value.content, written, shown)?;
        entries.push(Entry::kept(position, &row.value.harness, content).posted(row.value.at));
    }
    Ok(entries)
}

pub fn joined(position: u64, generation: u32, mut pieces: Vec<Piece>) -> Result<String> {
    pieces.retain(|piece| piece.generation == generation);
    pieces.sort_by_key(|piece| piece.start);
    let mut text = String::new();
    for piece in pieces {
        let Some(added) = added(&text, &piece) else {
            return Err(format!("a part of entry {position} is missing").into());
        };
        text.push_str(added);
    }
    Ok(text)
}

fn added<'a>(text: &str, piece: &'a Piece) -> Option<&'a str> {
    let start = usize::try_from(piece.start).ok()?;
    let known = text.get(start..)?;
    let is_repeated = known.starts_with(&piece.text);
    if is_repeated {
        Some("")
    } else {
        piece.text.strip_prefix(known)
    }
}

fn files(mut pictures: Vec<SentPicture>) -> Vec<ImageFile> {
    pictures.sort_by_key(|picture| picture.number);
    let files = pictures.into_iter().map(|picture| picture.file);
    files.map(ImageFile).collect()
}

pub(super) fn content(
    position: u64,
    stored: StoredContent,
    pieces: Vec<Piece>,
    pictures: Vec<SentPicture>,
) -> Result<Content> {
    Ok(match stored {
        StoredContent::User {
            delivery,
            message,
            is_steered,
            from,
            how,
        } => Content::Text(Text {
            uuid: message,
            delivery: delivery.into(),
            is_steered,
            from: from.map(Sender::from),
            how: how.map(Into::into),
            files: files(pictures),
            ..Text::new(Speaker::User, None, joined(position, 0, pieces)?)
        }),
        StoredContent::Said { by, message_id } => {
            let text = joined(position, 0, pieces)?;
            Content::Text(Text::new(by.into(), message_id, text))
        }
        StoredContent::Tool {
            id,
            title,
            kind,
            progress,
            body,
            thread,
        } => {
            let StoredToolBody {
                content,
                paths,
                input,
            } = match body {
                Body::Inline(body) => body,
                Body::Pieces { generation } => {
                    serde_json::from_str(&joined(position, generation, pieces)?)?
                }
            };
            let (content, run) = parted(content);
            let mut call = ToolCall::new(ToolPatch {
                id,
                title: Some(title),
                kind: Some(kind.into()),
                status: None,
                content: Some(content),
                paths: Some(paths),
                input: Some(into_each(input)),
                thread: thread.map(ThreadId),
                images: Vec::new(),
                kept: Some(files(pictures)),
                run: None,
            });
            call.run = run;
            Content::Tool(call.at(progress.into()))
        }
        StoredContent::Page {
            title,
            height,
            source,
        } => Content::Page(Page {
            title,
            height,
            source,
        }),
        StoredContent::Plan(steps) => {
            let generation = pieces.iter().map(|piece| piece.generation).max();
            Content::Plan(match generation {
                Some(generation) => serde_json::from_str(&joined(position, generation, pieces)?)?,
                None => into_each(steps),
            })
        }
    })
}

pub fn replay(kept: &mut Kept, save: &Save) {
    let collected = &save.collected;
    kept.last = kept.last.max(collected.last);
    kept.entries
        .retain(|entry| !collected.withdrawn.contains(&entry.key));
    for change in &collected.entries {
        let position = change.position;
        let entry = || {
            let content = change.content.clone().into();
            Entry::kept(position, &change.harness, content).posted(change.at)
        };
        let found = kept
            .entries
            .binary_search_by_key(&position, |entry| entry.key);
        match (found, &change.content) {
            (Ok(at), Changed::Grown(grown)) if grown.from > 0 => {
                kept.entries[at].grow(&grown.text);
            }
            (Ok(at), _) => kept.entries[at] = entry(),
            (Err(at), content) => {
                kept.entries.insert(at, entry());
                if matches!(content, Changed::Grown(grown) if grown.speaker == Speaker::Break) {
                    kept.sessions
                        .retain(|harness, _| *harness == change.harness);
                }
            }
        }
    }
    kept.sessions.extend(save.sessions.iter().cloned());
    if let Some(topics) = &save.topics.list {
        kept.topics.clone_from(topics);
    }
    if let Some(pins) = &save.pins {
        kept.pins.clone_from(pins);
    }
    kept.told
        .retain(|note, _| !collected.withdrawn.contains(note));
    kept.told.extend(save.topics.told.clone());
    for run in &save.sub_agents {
        kept.sub_agents.retain(|old| old.about.id != run.about.id);
        kept.sub_agents.push(run.clone());
    }
}
