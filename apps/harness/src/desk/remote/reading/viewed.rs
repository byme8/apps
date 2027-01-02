use std::collections::BTreeMap;

use harness_remote::wire::{FromHost, Picture, RowChange, Standing};

use super::{rows, standing};
use crate::desk::talk::Talk;
use crate::link::change::{Appearance, Change};
use crate::link::outlet::Look;
use crate::link::outlet::conversation::Sent;
use crate::link::outlet::parts::Parts;
use crate::link::standing::Composed;
use crate::thread::ThreadId;
use crate::thread::transcript::Entry;

const MOST_ENTRIES: usize = 200;
const MOST_BYTES: usize = 768 * 1024;

pub struct Viewed {
    pub thread: ThreadId,
    first: u64,
    has_earlier: bool,
    was_read: bool,
    standing: Option<Standing>,
    sent: Sent,
}

fn with_look<T>(talk: &Talk, entries: &[Entry], act: impl FnOnce(&Look) -> T) -> Option<T> {
    let view = talk.view(None)?;
    Some(act(&Look {
        appearance: Appearance::System,
        sidebar_width: 0,
        folders: &[],
        is_listed: true,
        list: &[],
        names: talk.thread.names(),
        note: None,
        dialog: None,
        parts: &Parts::default(),
        head: None,
        standing: &Default::default(),
        composed: &Composed::default(),
        scope: None,
        entries,
        changes: view.changes,
        shape: view.shape,
        draw: &|entry| talk.row_in(None, entry, || None),
        drawn: &|key| talk.drawn_in(None, key),
        bodies: &BTreeMap::new(),
    }))
}

fn all(talk: &Talk) -> &[Entry] {
    talk.view(None).map_or(&[], |view| view.entries)
}

fn start_below(talk: &Talk, entries: &[Entry]) -> usize {
    let mut bytes = 0;
    let fits = |entry: &&Entry| {
        let row = rows::row(talk.row_in(None, entry, || None));
        let is_first = bytes == 0;
        bytes += serde_json::to_vec(&row).map_or(0, |row| row.len());
        is_first || bytes <= MOST_BYTES
    };
    let newest = entries.iter().rev().take(MOST_ENTRIES);
    entries.len() - newest.take_while(fits).count()
}

impl Viewed {
    pub fn new(thread: ThreadId) -> Self {
        Self {
            thread,
            first: 0,
            has_earlier: false,
            was_read: false,
            standing: None,
            sent: Sent::default(),
        }
    }

    fn begin_at(&mut self, entries: &[Entry], start: usize) {
        self.has_earlier = start > 0;
        self.first = match entries.get(start) {
            Some(entry) if self.has_earlier => entry.key,
            _ => 0,
        };
    }

    fn start_in(&self, entries: &[Entry]) -> usize {
        entries.partition_point(|entry| entry.key < self.first)
    }

    pub fn news(&mut self, talk: &Talk) -> Option<FromHost> {
        let is_read = talk.is_read();
        if self.standing.is_none() && !is_read && talk.unreadable().is_none() {
            return None;
        }
        let entries = all(talk);
        let is_newly_read = is_read && !self.was_read;
        let has_lost_all = self.has_earlier && self.start_in(entries) == entries.len();
        if self.standing.is_none() || is_newly_read || has_lost_all {
            self.was_read = is_read;
            return self.picture(talk, entries);
        }
        let changes = self.changes(talk, entries)?;
        (!changes.is_empty()).then_some(FromHost::Changed {
            thread: self.thread.0,
            changes,
        })
    }

    fn picture(&mut self, talk: &Talk, entries: &[Entry]) -> Option<FromHost> {
        let start = start_below(talk, entries);
        self.begin_at(entries, start);
        self.sent = Sent::default();
        let changes = with_look(talk, &entries[start..], |look| self.sent.changes(look))?;
        let shown = changes.into_iter().find_map(|change| match change {
            Change::Picture { entries, .. } => Some(entries),
            _ => None,
        });
        let standing = standing::of(talk);
        self.standing = Some(standing.clone());
        Some(FromHost::Picture(Picture {
            thread: self.thread.0,
            standing,
            entries: shown?.into_iter().map(rows::entry).collect(),
            has_earlier: self.has_earlier,
        }))
    }

    fn changes(&mut self, talk: &Talk, entries: &[Entry]) -> Option<Vec<RowChange>> {
        let start = self.start_in(entries);
        let changes = with_look(talk, &entries[start..], |look| self.sent.changes(look))?;
        let mut changes: Vec<RowChange> = changes.into_iter().filter_map(rows::change).collect();
        let standing = standing::of(talk);
        if self.standing.as_ref() != Some(&standing) {
            self.standing = Some(standing.clone());
            changes.push(RowChange::Standing { standing });
        }
        Some(changes)
    }

    pub fn earlier(&mut self, talk: &Talk, before: u64) -> Option<FromHost> {
        self.standing.as_ref()?;
        let thread = self.thread.0;
        if before > self.first {
            return Some(FromHost::Earlier {
                thread,
                entries: Vec::new(),
                has_earlier: self.has_earlier,
            });
        }
        let entries = all(talk);
        let older = &entries[..self.start_in(entries)];
        let start = start_below(talk, older);
        let older = &older[start..];
        let shown = with_look(talk, older, |look| self.sent.earlier(look))?;
        self.begin_at(entries, start);
        Some(FromHost::Earlier {
            thread,
            entries: shown.into_iter().map(rows::entry).collect(),
            has_earlier: self.has_earlier,
        })
    }
}
