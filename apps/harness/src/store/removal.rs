use std::path::{Path, PathBuf};

use rust_database::{Entity, Id, Query, Result, Snapshot};

use super::conversation::Open;
use super::conversation::entities::{Piece, SentPicture, StoredEntry, StoredSession};
use super::conversation::sub_agents::{RunPiece, StoredRun};
use super::conversation::topics::{StoredPart, StoredTopic};
use super::conversation::writes::Writes;
use super::images;
use super::list::entities::{APP, GROUP, StoredApp, StoredThread, StoredUnsent};
use super::list::unsent;
use super::list::write::{Found, row};
use super::pages;
use super::pins::StoredPin;
use crate::thread::message::ImageFile;

const BATCH: usize = 1_000;
const BATCH_BYTES: usize = 16 * 1024 * 1024;

pub enum Erased {
    Whole,
    Some,
    Stuck(String),
}

pub fn mark(open: &Open, thread: u64, files: &[ImageFile]) -> Result<bool> {
    let view = &open.view()?;
    let found: Found<StoredThread> = row(view, thread)?;
    let Some((_, before)) = &found else {
        return Ok(false);
    };
    let unsent = unsent::read(view, thread, &before.unsent)?.unwrap_or_default();
    let mut left_files = before.left_files.clone();
    for file in files.iter().chain(unsent.all_images()) {
        if !left_files.contains(&file.0) {
            left_files.push(file.0.clone());
        }
    }
    let marked = StoredThread {
        folder: PathBuf::new(),
        title: None,
        group: None,
        picks: Vec::new(),
        unsent: StoredUnsent::Nothing,
        removed: true,
        left_files,
        parent: None,
        creator: None,
        ..before.clone()
    };
    let mut writes = Writes::new(GROUP);
    writes.put_at(GROUP, thread, found, marked);
    shrink_due(view, &mut writes, true)?;
    writes.commit(open)?;
    Ok(true)
}

fn shrink_due(view: &Snapshot, writes: &mut Writes, must_shrink: bool) -> Result<()> {
    let app: Found<StoredApp> = row(view, APP)?;
    if let Some((_, before)) = &app {
        let due = StoredApp {
            must_shrink,
            ..before.clone()
        };
        writes.put_at(GROUP, APP, app, due);
    }
    Ok(())
}

pub fn is_shrunk(open: &Open) -> Result<()> {
    let mut writes = Writes::new(GROUP);
    shrink_due(&open.view()?, &mut writes, false)?;
    writes.commit(open)
}

fn delete_some<T: Entity>(view: &Snapshot, thread: u64, writes: &mut Writes) -> Result<()> {
    let records = view.collection_by_name(T::NAME)?;
    let mut bytes = 0;
    for id in Query::<T>::group(thread).ids(view, None, BATCH)?.rows {
        let Some(record) = records.get_raw(id.raw())? else {
            continue;
        };
        writes.delete(id, record.version);
        bytes += record.body.len();
        if bytes >= BATCH_BYTES {
            break;
        }
    }
    Ok(())
}

fn delete_pictures(
    view: &Snapshot,
    folder: &Path,
    thread: u64,
    writes: &mut Writes,
) -> Result<Option<String>> {
    let mut problem = None;
    let pictures = Query::<SentPicture>::group(thread).page(view, None, BATCH)?;
    for row in pictures.rows {
        match images::delete(folder, &ImageFile(row.value.file)) {
            Ok(()) => writes.delete(row.id, row.version),
            Err(e) => problem = Some(e.to_string()),
        }
    }
    Ok(problem)
}

fn delete_row(
    view: &Snapshot,
    folder: &Path,
    thread: u64,
    writes: &mut Writes,
) -> Result<Option<String>> {
    let found: Found<StoredThread> = row(view, thread)?;
    let Some((version, row)) = found.filter(|(_, row)| row.removed) else {
        return Ok(None);
    };
    for file in row.left_files {
        if let Err(e) = images::delete(folder, &ImageFile(file)) {
            return Ok(Some(e.to_string()));
        }
    }
    if let Err(e) = pages::delete_of(folder, thread) {
        return Ok(Some(e.to_string()));
    }
    writes.delete(Id::<StoredThread>::new(thread), version);
    Ok(None)
}

pub fn erase_some(open: &Open, folder: &Path, thread: u64) -> Result<Erased> {
    let view = &open.view()?;
    let mut writes = Writes::new(thread);
    delete_some::<Piece>(view, thread, &mut writes)?;
    if writes.is_empty() {
        delete_some::<StoredEntry>(view, thread, &mut writes)?;
    }
    if writes.is_empty() {
        delete_some::<StoredTopic>(view, thread, &mut writes)?;
    }
    if writes.is_empty() {
        delete_some::<StoredPart>(view, thread, &mut writes)?;
    }
    if writes.is_empty() {
        delete_some::<StoredPin>(view, thread, &mut writes)?;
    }
    if writes.is_empty() {
        delete_some::<RunPiece>(view, thread, &mut writes)?;
    }
    if writes.is_empty() {
        delete_some::<StoredRun>(view, thread, &mut writes)?;
    }
    if writes.is_empty() {
        delete_some::<StoredSession>(view, thread, &mut writes)?;
    }
    let mut problem = None;
    if writes.is_empty() {
        problem = delete_pictures(view, folder, thread, &mut writes)?;
    }
    if writes.is_empty() && problem.is_none() {
        problem = delete_row(view, folder, thread, &mut writes)?;
    }
    let is_whole = writes.is_empty();
    writes.commit(open)?;
    Ok(match problem {
        Some(e) => Erased::Stuck(e),
        None if is_whole => Erased::Whole,
        None => Erased::Some,
    })
}
