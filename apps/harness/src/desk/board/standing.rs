use std::collections::BTreeMap;

use super::cards::{Card, Column, Label, card_of};
use super::reports::Said;
use crate::desk::Desk;
use crate::desk::talk::Talk;
use crate::store::now;
use crate::store::record::Record;
use crate::store::standing::{PlacedBy, Standing};
use crate::thread::ThreadId;
use crate::thread::ending::{Course, End};

const NO_ANSWER: &str = "The agent ended its turn without an answer.";
const CLEARED: &str = "The conversation was cleared.";

fn why_stopped(end: End) -> String {
    match end {
        End::Stopped(reason) => reason,
        _ => NO_ANSWER.to_string(),
    }
}

impl Desk {
    pub(in crate::desk) fn turned(&mut self, thread: ThreadId, course: Course) {
        let said = self.said_at_end(thread, &course);
        self.turned_for_sorting(thread, &course);
        let is_seen = self.is_seen(thread);
        match said {
            Said::Nothing => {}
            Said::Working => return,
            Said::Stands(placed) => {
                self.write_down(thread, |record| {
                    record.standing = placed.standing;
                    record.line = placed.line;
                    record.placing = placed.placing;
                    record.has_talked = true;
                    record.unseen = !is_seen;
                });
                return;
            }
        }
        let is_leaving = self.leaving.is_some();
        let why_failed = self.talks.get(&thread).and_then(Talk::why_failed);
        self.write_down(thread, |record| match course {
            Course::Rests => {}
            Course::Goes => {
                record.place(Standing::Working, String::new());
                record.has_talked = true;
            }
            Course::Ended(End::Replied(line)) => {
                record.place(Standing::Reply, line);
                record.has_talked = true;
                record.unseen = !is_seen;
            }
            Course::Ended(End::Cleared) => {
                record.place(Standing::Reply, CLEARED.to_string());
                record.placing.placed_by = Some(PlacedBy::User);
                record.has_talked = false;
                record.unseen = !is_seen;
            }
            Course::Ended(End::Stopped(_) | End::Silent) if is_leaving => {
                if record.standing != Standing::Waiting {
                    record.was_cut_off();
                }
            }
            Course::Ended(end @ (End::Stopped(_) | End::Silent)) => {
                record.place(Standing::Stopped, why_stopped(end));
                record.has_talked = true;
                record.unseen = !is_seen;
            }
            Course::Ended(End::Failed(reason)) => {
                let line = reason.or(why_failed).unwrap_or_default();
                if record.standing == Standing::Working {
                    record.place(Standing::Failed, line);
                } else {
                    record.standing = Standing::Failed;
                    record.line = line;
                }
            }
        });
    }

    pub(in crate::desk) fn card(&self, record: &Record) -> Option<Card> {
        let talk = self.talks.get(&record.id);
        let card = card_of(record, talk, self.is_unknown(record))?;
        if card.label == Some(Label::Waiting) {
            let line = self.line_of_waiting(record);
            return Some(Card {
                line,
                can_move: false,
                ..card
            });
        }
        if self.reports.keeps(record.id) {
            return Some(card.kept_at_work(&record.line));
        }
        if self.is_being_sorted(record) {
            return Some(card.being_sorted());
        }
        Some(card)
    }

    fn column(&self, record: &Record) -> Option<Column> {
        let card = self.card(record)?;
        if card.column != Column::Working || record.standing == Standing::Working {
            return Some(card.column);
        }
        card_of(record, None, self.is_unknown(record)).map(|card| card.column)
    }

    pub(super) fn know_column(&mut self, thread: ThreadId) {
        let record = self.store.thread(thread);
        let column = record.and_then(|record| self.column(record));
        if let (Some(columns), Some(column)) = (&mut self.listing.columns, column) {
            columns.insert(thread, column);
        }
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
