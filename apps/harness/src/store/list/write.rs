use rust_database::{Entity, Id, Reader, Result, Snapshot};

use super::change::{ListChange, ThreadChange};
use super::convert::{arranged, stored_group};
use super::entities::{
    APP, GROUP, StoredApp, StoredGroup, StoredStanding, StoredThread, StoredUnsent,
};
use super::unsent;
use crate::store::conversation::writes::Writes;
use crate::store::conversation::{Open, Save, is_hopeless};
use crate::store::now;
use crate::store::record::Record;

pub type Found<T> = Option<(u64, T)>;

pub fn row<T: Entity>(view: &Snapshot, id: u64) -> Result<Found<T>> {
    view.versioned(Id::<T>::new(id))
}

pub fn blank(record: &Record) -> StoredThread {
    StoredThread {
        harness: record.harness.clone(),
        folder: record.folder.clone(),
        title: None,
        group: None,
        picks: Vec::new(),
        unsent: StoredUnsent::Nothing,
        started: record.started,
        settled: false,
        unseen: false,
        created: record.created,
        used: record.used,
        last: 0,
        removed: false,
        left_files: Vec::new(),
        parent: None,
        creator: None,
        folded: false,
        aside: false,
        halted: false,
        has_given_title: false,
        notes_seen: None,
        mode_due: None,
        standing: StoredStanding::Reply,
        line: String::new(),
        since: record.since,
        progress: String::new(),
        is_risky: false,
        placed_by: None,
        is_cut_off: false,
        has_talked: false,
        task: None,
        briefing: None,
    }
}

fn thread(view: &Snapshot, writes: &mut Writes, change: &ThreadChange) -> Result<()> {
    let record = &change.record;
    let id = record.id.0;
    let found: Found<StoredThread> = row(view, id)?;
    let before = found.as_ref().map(|(_, row)| row.clone());
    let before = before.unwrap_or_else(|| blank(record));
    if before.removed {
        return Ok(());
    }
    let mut row = arranged(record, before);
    if change.has_new_unsent {
        row.unsent = unsent::put(view, writes, id, &row.unsent, &record.unsent)?;
    }
    writes.put_at(GROUP, id, found, row);
    Ok(())
}

pub fn count(view: &Snapshot, writes: &mut Writes, save: &Save) -> Result<()> {
    let id = save.thread.0;
    let found: Found<StoredThread> = row(view, id)?;
    let mut row = match &found {
        Some((_, row)) => row.clone(),
        None => StoredThread {
            started: !save.collected.entries.is_empty(),
            ..blank(&Record::new(
                save.thread,
                &save.harness,
                &save.folder,
                now(),
            ))
        },
    };
    row.last = row.last.max(save.collected.last);
    if let Some(unsent) = &save.unsent {
        row.unsent = unsent::put(view, writes, id, &row.unsent, unsent)?;
    }
    writes.put_at(GROUP, id, found, row);
    Ok(())
}

pub fn write(open: &Open, change: &ListChange) -> Result<()> {
    let view = &open.view()?;
    let mut writes = Writes::new(GROUP);
    if let Some(app) = &change.app {
        let found: Found<StoredApp> = row(view, APP)?;
        let app = StoredApp {
            must_shrink: found.as_ref().is_some_and(|(_, app)| app.must_shrink),
            ..app.clone()
        };
        writes.put_at(GROUP, APP, found, app);
    }
    for (group, place) in &change.groups {
        let id = group.id.0;
        let found: Found<StoredGroup> = row(view, id)?;
        writes.put_at(GROUP, id, found, stored_group(group, *place));
    }
    for group in &change.gone_groups {
        let found: Found<StoredGroup> = row(view, group.0)?;
        if let Some((version, _)) = found {
            writes.delete(Id::<StoredGroup>::new(group.0), version);
        }
    }
    for change in &change.threads {
        thread(view, &mut writes, change)?;
    }
    writes.commit(open)
}

fn name(part: &ListChange) -> &'static str {
    if part.app.is_some() {
        "The state of the window"
    } else if part.threads.is_empty() {
        "A group"
    } else {
        "The state of a thread"
    }
}

pub fn write_each(
    open: &Open,
    change: &mut ListChange,
    mut lost: impl FnMut(&str, String),
) -> Result<()> {
    let mut parts = std::mem::take(change).parts().into_iter();
    while let Some(part) = parts.next() {
        match write(open, &part) {
            Err(e) if is_hopeless(&e.to_string()) => lost(name(&part), e.to_string()),
            Err(e) => {
                *change = part;
                for left in parts {
                    change.merge(left);
                }
                return Err(e);
            }
            Ok(()) => {}
        }
    }
    Ok(())
}
