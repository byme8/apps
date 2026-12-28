use std::collections::{BTreeMap, HashMap};

use rust_database::{Entity, Layout, Query, Result, Row, Snapshot};
use serde::{Deserialize, Serialize};

use super::convert::into_each;
use super::writes::Writes;
use super::{Save, all};
use crate::thread::topics::{Got, Range, Told, Topic};

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct StoredRange {
    pub from: u64,
    pub to: u64,
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "topics", unique(of_thread = (thread, number)))]
pub struct StoredTopic {
    pub thread: u64,
    pub number: u32,
    pub title: String,
    pub mention: String,
    pub is_finished: bool,
    pub builds_on: Vec<u32>,
    pub text: String,
    pub ranges: Vec<StoredRange>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredGot {
    Whole,
    Text,
    Mention,
    Counted,
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "context_parts", ascending(by_entry = (thread, entry)))]
pub struct StoredPart {
    pub thread: u64,
    pub entry: u64,
    pub number: u32,
    pub title: String,
    pub ranges: Vec<StoredRange>,
    pub got: StoredGot,
    pub text: String,
}

impl From<Range> for StoredRange {
    fn from(Range { from, to }: Range) -> Self {
        Self { from, to }
    }
}

impl From<StoredRange> for Range {
    fn from(StoredRange { from, to }: StoredRange) -> Self {
        Self { from, to }
    }
}

impl From<Got> for StoredGot {
    fn from(got: Got) -> Self {
        match got {
            Got::Whole => Self::Whole,
            Got::Text => Self::Text,
            Got::Mention => Self::Mention,
            Got::Counted => Self::Counted,
        }
    }
}

impl From<StoredGot> for Got {
    fn from(got: StoredGot) -> Self {
        match got {
            StoredGot::Whole => Self::Whole,
            StoredGot::Text => Self::Text,
            StoredGot::Mention => Self::Mention,
            StoredGot::Counted => Self::Counted,
        }
    }
}

impl From<StoredTopic> for Topic {
    fn from(stored: StoredTopic) -> Self {
        Self {
            number: stored.number,
            title: stored.title,
            mention: stored.mention,
            is_finished: stored.is_finished,
            builds_on: stored.builds_on,
            text: stored.text,
            ranges: into_each(stored.ranges),
        }
    }
}

fn stored(thread: u64, topic: &Topic) -> StoredTopic {
    StoredTopic {
        thread,
        number: topic.number,
        title: topic.title.clone(),
        mention: topic.mention.clone(),
        is_finished: topic.is_finished,
        builds_on: topic.builds_on.clone(),
        text: topic.text.clone(),
        ranges: into_each(topic.ranges.clone()),
    }
}

fn parts_of(thread: u64, entry: u64) -> Query<StoredPart> {
    Query::range::<u64>("by_entry", thread, entry..=entry)
}

pub fn write(view: &Snapshot, writes: &mut Writes, save: &Save) -> Result<()> {
    let thread = save.thread.0;
    if let Some(topics) = &save.topics.list {
        let rows = all(view, Query::<StoredTopic>::group(thread))?;
        let rows = rows.into_iter().map(|row| (row.value.number, row));
        let mut found: HashMap<u32, Row<StoredTopic>> = rows.collect();
        for topic in topics {
            writes.put(found.remove(&topic.number), stored(thread, topic));
        }
        writes.delete_all(found.into_values().collect());
    }
    for (entry, told) in &save.topics.told {
        withdraw(view, writes, thread, *entry)?;
        for (number, told) in (0..).zip(told) {
            writes.create(StoredPart {
                thread,
                entry: *entry,
                number,
                title: told.title.clone(),
                ranges: into_each(told.ranges.clone()),
                got: told.got.into(),
                text: told.text.clone(),
            });
        }
    }
    Ok(())
}

pub fn withdraw(view: &Snapshot, writes: &mut Writes, thread: u64, entry: u64) -> Result<()> {
    writes.delete_all(all(view, parts_of(thread, entry))?);
    Ok(())
}

pub fn read(view: &Snapshot, thread: u64) -> Result<Vec<Topic>> {
    let mut topics: Vec<Topic> = all(view, Query::<StoredTopic>::group(thread))?
        .into_iter()
        .map(|row| row.value.into())
        .collect();
    topics.sort_by_key(|topic| topic.number);
    Ok(topics)
}

pub fn read_told(view: &Snapshot, thread: u64) -> Result<BTreeMap<u64, Vec<Told>>> {
    let mut parts: Vec<StoredPart> = all(view, Query::<StoredPart>::group(thread))?
        .into_iter()
        .map(|row| row.value)
        .collect();
    parts.sort_by_key(|part| (part.entry, part.number));
    let mut told: BTreeMap<u64, Vec<Told>> = BTreeMap::new();
    for part in parts {
        told.entry(part.entry).or_default().push(Told {
            title: part.title,
            ranges: into_each(part.ranges),
            got: part.got.into(),
            text: part.text,
        });
    }
    Ok(told)
}
