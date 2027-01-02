use std::collections::BTreeMap;

use super::cards::{Card, Column, card_of};
use crate::desk::Desk;
use crate::desk::talk::Talk;
use crate::store::now;
use crate::store::record::Record;
use crate::store::standing::Standing;
use crate::thread::ThreadId;
use crate::thread::ending::{Course, End};

impl Desk {
    pub(in crate::desk) fn turned(&mut self, thread: ThreadId, course: Course) {
        let is_seen = self.is_seen(thread);
        let is_leaving = self.leaving.is_some();
        let why_failed = self.talks.get(&thread).and_then(Talk::why_failed);
        self.write_down(thread, |record| match course {
            Course::Rests => {}
            Course::Goes => {
                record.standing = Standing::Working;
                record.line.clear();
            }
            Course::Ended(End::Replied(line)) => {
                record.standing = Standing::Reply;
                record.line = line;
                record.unseen = !is_seen;
            }
            Course::Ended(End::Stopped(_)) if is_leaving => record.was_cut_off(),
            Course::Ended(End::Stopped(reason)) => {
                record.standing = Standing::Stopped;
                record.line = reason;
                record.unseen = !is_seen;
            }
            Course::Ended(End::Failed(reason)) => {
                record.standing = Standing::Failed;
                record.line = reason.or(why_failed).unwrap_or_default();
            }
        });
    }

    pub(super) fn card(&self, record: &Record) -> Option<Card> {
        let talk = self.talks.get(&record.id);
        card_of(record, talk, self.is_unknown(record))
    }

    fn column(&self, record: &Record) -> Option<Column> {
        let card = self.card(record)?;
        if card.column != Column::Working || record.standing == Standing::Working {
            return Some(card.column);
        }
        card_of(record, None, self.is_unknown(record)).map(|card| card.column)
    }

    pub(in crate::desk) fn has_new_column(&self, thread: ThreadId) -> bool {
        let Some(columns) = &self.listing.columns else {
            return false;
        };
        let record = self.store.thread(thread);
        let column = record.and_then(|record| self.column(record));
        columns.get(&thread).copied() != column
    }

    pub(in crate::desk) fn follow_columns(&mut self) {
        if !self.store.is_listed() {
            return;
        }
        let records = self.store.saved().threads.iter();
        let columns: BTreeMap<ThreadId, Column> = records
            .filter_map(|record| Some((record.id, self.column(record)?)))
            .collect();
        let before = self.listing.columns.replace(columns.clone());
        let Some(before) = before else {
            return;
        };
        let moved = columns
            .iter()
            .filter(|(thread, column)| before.get(thread) != Some(column));
        for (thread, _) in moved {
            self.write_down(*thread, |record| record.since = now());
        }
    }
}
