mod boards;
pub mod change;
mod convert;
pub mod entities;
pub mod older;
mod standing;
pub mod unsent;
pub mod write;

use std::collections::HashSet;

use rust_database::{Entity, Query, Result, Snapshot};

use super::conversation::entities::StoredEntry;
use super::conversation::{first, session_of};
use super::record::{Record, Saved};
use crate::thread::ThreadId;
use entities::{APP, GROUP, StoredApp, StoredGroup, StoredThread};

#[derive(Default)]
pub struct Listed {
    pub saved: Saved,
    pub has_app: bool,
    pub must_shrink: bool,
    pub stored: HashSet<ThreadId>,
    pub removed: Vec<ThreadId>,
    pub empty: Vec<ThreadId>,
    pub pictures: HashSet<String>,
    pub unreadable_threads: usize,
    pub unreadable_groups: usize,
}

enum Found<T> {
    Row(T),
    Unreadable,
}

fn rows<T: Entity>(view: &Snapshot) -> Result<Vec<(u64, Found<T>)>> {
    let records = view.collection_by_name(T::NAME)?;
    let mut rows = Vec::new();
    for id in Query::<T>::group(GROUP).ids(view, None, usize::MAX)?.rows {
        if let Some(record) = records.get_raw(id.raw())? {
            let row = T::decode(&record.body).map_or(Found::Unreadable, Found::Row);
            rows.push((id.raw(), row));
        }
    }
    Ok(rows)
}

fn has_entry(view: &Snapshot, thread: u64) -> Result<bool> {
    let entries = Query::<StoredEntry>::range::<u64>("by_position", thread, ..);
    Ok(first(view, &entries)?.is_some())
}

impl Listed {
    fn groups(&mut self, view: &Snapshot) -> Result<()> {
        let mut placed = Vec::new();
        for (id, found) in rows::<StoredGroup>(view)? {
            self.saved.next = self.saved.next.max(id + 1);
            match found {
                Found::Row(group) => placed.push((group.place, convert::group(id, group))),
                Found::Unreadable => self.unreadable_groups += 1,
            }
        }
        placed.sort_by_key(|(place, group)| (*place, group.id));
        self.saved.groups = placed.into_iter().map(|(_, group)| group).collect();
        Ok(())
    }

    fn threads(&mut self, view: &Snapshot) -> Result<()> {
        for (id, found) in rows::<StoredThread>(view)? {
            self.saved.next = self.saved.next.max(id + 1);
            self.stored.insert(ThreadId(id));
            match found {
                Found::Row(row) => self.thread(view, id, row)?,
                Found::Unreadable => self.unreadable_threads += 1,
            }
        }
        Ok(())
    }

    fn thread(&mut self, view: &Snapshot, id: u64, row: StoredThread) -> Result<()> {
        self.pictures.extend(row.left_files.iter().cloned());
        if row.removed {
            self.removed.push(ThreadId(id));
            return Ok(());
        }
        let Some(unsent) = unsent::read(view, id, &row.unsent)? else {
            self.unreadable_threads += 1;
            return Ok(());
        };
        let is_begun = row.started || row.has_given_title || row.last != 0;
        let is_blank = !is_begun && unsent.is_empty();
        if is_blank && !has_entry(view, id)? {
            self.empty.push(ThreadId(id));
            return Ok(());
        }
        let session = first(view, &session_of(id, &row.harness))?;
        let own = session.filter(|row| !row.value.is_to_fork);
        let session = own.map(|row| row.value.session);
        let record: Record = convert::record(id, row, unsent, session);
        let pictures = record.images().map(|image| image.0.clone());
        self.pictures.extend(pictures);
        self.saved.threads.push(record);
        Ok(())
    }

    pub fn is_readable(&self) -> bool {
        self.unreadable_threads + self.unreadable_groups == 0
    }

    pub fn notices(&self) -> impl Iterator<Item = String> {
        let counts = [
            (self.unreadable_threads, "thread"),
            (self.unreadable_groups, "group"),
        ];
        let counts = counts.into_iter().filter(|(count, _)| *count > 0);
        counts.map(|(count, what)| {
            let plural = if count == 1 { "" } else { "s" };
            format!("{count} {what}{plural} could not be read.")
        })
    }
}

pub fn read(view: &Snapshot) -> Result<Listed> {
    let app: write::Found<StoredApp> = write::row(view, APP)?;
    let mut listed = Listed {
        has_app: app.is_some(),
        ..Listed::default()
    };
    if let Some((_, app)) = app {
        listed.must_shrink = app.must_shrink;
        listed.saved = convert::saved(app);
    }
    listed.groups(view)?;
    listed.threads(view)?;
    listed.saved.repair();
    listed.saved.forget_group_boards();
    Ok(listed)
}
