use std::ops::RangeInclusive;

use rust_database::{Query, Result, Snapshot};

use super::content::{Body, StoredContent, StoredToolKind};
use super::entities::StoredEntry;
use super::load::content;
use super::{Save, all, pictures_of, pieces_of, sub_agents};
use crate::store::list::entities::StoredThread;
use crate::store::list::write::{Found, row};
use crate::thread::ThreadId;
use crate::thread::sub_agents::KeptRun;
use crate::thread::tool_call::ToolCall;
use crate::thread::topics::TopicsChange;
use crate::thread::transcript::Content;
use crate::thread::transcript::saving::{Change, Changed, Collected};

fn is_forgotten(call: &mut ToolCall, now: u64) -> bool {
    call.lose_run();
    call.forget_old_script(now)
}

fn may_hold_script(content: &StoredContent) -> bool {
    match content {
        StoredContent::Tool { kind, body, .. } => {
            *kind == StoredToolKind::Execute || matches!(body, Body::Inline(_))
        }
        _ => false,
    }
}

pub fn last_entry(view: &Snapshot, thread: ThreadId) -> Result<Option<u64>> {
    let found: Found<StoredThread> = row(view, thread.0)?;
    Ok(found.map(|(_, row)| row.last))
}

pub fn without_old_scripts(
    view: &Snapshot,
    thread: ThreadId,
    positions: RangeInclusive<u64>,
    now: u64,
) -> Result<Vec<Change>> {
    let heads = Query::<StoredEntry>::range::<u64>("by_position", thread.0, positions);
    let mut changes = Vec::new();
    for row in all(view, heads)? {
        let StoredEntry {
            position,
            harness,
            at,
            content: stored,
            ..
        } = row.value;
        if !may_hold_script(&stored) {
            continue;
        }
        let pieces = all(view, pieces_of(thread.0, position))?;
        let pictures = all(view, pictures_of(thread.0, position))?;
        let pieces = pieces.into_iter().map(|row| row.value).collect();
        let pictures = pictures.into_iter().map(|row| row.value).collect();
        if let Content::Tool(mut call) = content(position, stored, pieces, pictures)?
            && is_forgotten(&mut call, now)
        {
            changes.push(Change {
                position,
                harness,
                at,
                content: Changed::Tool(call),
            });
        }
    }
    Ok(changes)
}

pub fn sub_agents_without_old_scripts(
    view: &Snapshot,
    thread: ThreadId,
    now: u64,
) -> Result<Vec<KeptRun>> {
    let mut runs = sub_agents::read(view, thread.0)?;
    runs.retain_mut(|run| {
        let calls = run.entries.iter_mut().filter_map(|content| match content {
            Content::Tool(call) => Some(call),
            _ => None,
        });
        calls
            .map(|call| is_forgotten(call, now))
            .filter(|is_forgotten| *is_forgotten)
            .count()
            > 0
    });
    Ok(runs)
}

pub fn save_of(
    view: &Snapshot,
    thread: ThreadId,
    entries: Vec<Change>,
    sub_agents: Vec<KeptRun>,
) -> Result<Option<Save>> {
    let found: Found<StoredThread> = row(view, thread.0)?;
    let is_empty = entries.is_empty() && sub_agents.is_empty();
    Ok(found.filter(|_| !is_empty).map(|(_, row)| Save {
        thread,
        harness: row.harness,
        folder: row.folder,
        collected: Collected {
            last: row.last,
            entries,
            withdrawn: Vec::new(),
        },
        sessions: Vec::new(),
        topics: TopicsChange::default(),
        pins: None,
        sub_agents,
        unsent: None,
    }))
}
