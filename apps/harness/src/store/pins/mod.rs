use std::collections::HashMap;

use rust_database::{Entity, Layout, Query, Result, Row, Snapshot};
use serde::{Deserialize, Serialize};

use super::conversation::writes::Writes;
use super::conversation::{LONGEST_TITLE, Save, all, clipped};
use crate::thread::pins::{By, Pin, What, same_name};

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredBy {
    User,
    Agent,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum StoredWhat {
    Page { entry: u64 },
    Note { text: String, entry: Option<u64> },
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "pins")]
pub struct StoredPin {
    pub thread: u64,
    pub name: String,
    pub by: StoredBy,
    pub updated: u64,
    pub what: StoredWhat,
}

impl From<StoredPin> for Pin {
    fn from(stored: StoredPin) -> Self {
        Self {
            name: stored.name,
            by: match stored.by {
                StoredBy::User => By::User,
                StoredBy::Agent => By::Agent,
            },
            updated: stored.updated,
            what: match stored.what {
                StoredWhat::Page { entry } => What::Page { entry },
                StoredWhat::Note { text, entry } => What::Note { text, entry },
            },
        }
    }
}

fn stored(thread: u64, pin: &Pin) -> StoredPin {
    StoredPin {
        thread,
        name: clipped(&pin.name, LONGEST_TITLE),
        by: match pin.by {
            By::User => StoredBy::User,
            By::Agent => StoredBy::Agent,
        },
        updated: pin.updated,
        what: match &pin.what {
            What::Page { entry } => StoredWhat::Page { entry: *entry },
            What::Note { text, entry } => StoredWhat::Note {
                text: text.clone(),
                entry: *entry,
            },
        },
    }
}

fn rows(view: &Snapshot, thread: u64) -> Result<Vec<Row<StoredPin>>> {
    all(view, Query::<StoredPin>::group(thread))
}

pub fn write(view: &Snapshot, writes: &mut Writes, save: &Save) -> Result<()> {
    let Some(pins) = &save.pins else {
        return Ok(());
    };
    let thread = save.thread.0;
    let found = rows(view, thread)?.into_iter();
    let mut found: HashMap<String, Row<StoredPin>> =
        found.map(|row| (same_name(&row.value.name), row)).collect();
    for pin in pins {
        let pin = stored(thread, pin);
        writes.put(found.remove(&same_name(&pin.name)), pin);
    }
    writes.delete_all(found.into_values().collect());
    Ok(())
}

pub fn read(view: &Snapshot, thread: u64) -> Result<Vec<Pin>> {
    let rows = rows(view, thread)?.into_iter();
    Ok(rows.map(|row| row.value.into()).collect())
}
