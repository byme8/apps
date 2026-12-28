use std::ops::AddAssign;

use rust_database::{Entity, Id, Result, Row, Transaction};

use super::Open;

type Write = Box<dyn FnOnce(&mut Transaction<'_>) -> Result<()>>;

#[derive(Clone, Copy, Default)]
pub struct Tally {
    pub bytes: u64,
    pub records: u64,
}

impl AddAssign for Tally {
    fn add_assign(&mut self, more: Self) {
        self.bytes += more.bytes;
        self.records += more.records;
    }
}

pub struct Writes {
    thread: u64,
    tally: Tally,
    list: Vec<Write>,
}

impl Writes {
    pub fn new(thread: u64) -> Self {
        Self {
            thread,
            tally: Tally::default(),
            list: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    fn push(
        &mut self,
        bytes: usize,
        write: impl FnOnce(&mut Transaction<'_>) -> Result<()> + 'static,
    ) {
        self.tally += Tally {
            bytes: bytes as u64,
            records: 1,
        };
        self.list.push(Box::new(write));
    }

    fn push_value<T: Entity>(
        &mut self,
        value: T,
        write: impl FnOnce(&mut Transaction<'_>, &T) -> Result<()> + 'static,
    ) {
        let bytes = value.encode().map_or(0, |body| body.len());
        self.push(bytes, move |tx| write(tx, &value));
    }

    pub fn create<T: Entity>(&mut self, value: T) {
        self.create_in(self.thread, value);
    }

    pub fn create_in<T: Entity>(&mut self, group: u64, value: T) {
        self.push_value(value, move |tx, value| {
            tx.collection::<T>()?.create(group, value).map(drop)
        });
    }

    pub fn put_at<T: Entity + PartialEq>(
        &mut self,
        group: u64,
        id: u64,
        found: Option<(u64, T)>,
        value: T,
    ) {
        let version = match found {
            Some((_, old)) if old == value => return,
            Some((version, _)) => Some(version),
            None => None,
        };
        self.push_value(value, move |tx, value| {
            let mut records = tx.collection::<T>()?;
            match version {
                Some(version) => records.update(id, version, group, value),
                None => records.insert(id, group, value),
            }
        });
    }

    pub fn put<T: Entity + PartialEq>(&mut self, found: Option<Row<T>>, value: T) {
        let Some(row) = found else {
            self.create(value);
            return;
        };
        let found = Some((row.version, row.value));
        self.put_at(self.thread, row.id.raw(), found, value);
    }

    pub fn delete<T: Entity>(&mut self, id: Id<T>, version: u64) {
        self.push(0, move |tx| tx.collection::<T>()?.delete(id, version));
    }

    pub fn delete_all<T: Entity>(&mut self, rows: Vec<Row<T>>) {
        for row in rows {
            self.delete(row.id, row.version);
        }
    }

    pub fn commit(self, open: &Open) -> Result<()> {
        if self.is_empty() {
            return Ok(());
        }
        let Self { tally, list, .. } = self;
        open.db
            .transaction(|tx| list.into_iter().try_for_each(|write| write(tx)))?;
        let mut written = open.tally.get();
        written += tally;
        open.tally.set(written);
        Ok(())
    }
}
