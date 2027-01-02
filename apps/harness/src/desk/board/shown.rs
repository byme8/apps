use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::cards::{Card, Column, Label};
use crate::desk::Desk;
use crate::desk::talk::Talk;
use crate::link::around::board::{BoardCard, BoardColumn, BoardLabel};
use crate::list::model::{folder_choices, folder_name, title_of};
use crate::store::record::{Record, Saved};
use crate::store::standing::Standing;
use crate::thread::ThreadId;

impl From<Column> for BoardColumn {
    fn from(column: Column) -> Self {
        match column {
            Column::Waiting => Self::Waiting,
            Column::Working => Self::Working,
            Column::NeedsYou => Self::NeedsYou,
            Column::Done => Self::Done,
        }
    }
}

impl From<Label> for BoardLabel {
    fn from(label: Label) -> Self {
        match label {
            Label::Permission => Self::Permission,
            Label::Question => Self::Question,
            Label::Message => Self::Message,
            Label::Result => Self::Result,
            Label::Reply => Self::Reply,
            Label::Stopped => Self::Stopped,
            Label::Failed => Self::Failed,
        }
    }
}

fn above_listed(records: &HashMap<ThreadId, &Record>) -> HashSet<ThreadId> {
    let mut above = HashSet::new();
    for record in records.values().filter(|record| record.is_listed()) {
        let mut next = record.parent;
        while let Some(parent) = next.filter(|parent| above.insert(*parent)) {
            next = records.get(&parent).and_then(|record| record.parent);
        }
    }
    above
}

fn names(saved: &Saved) -> HashMap<PathBuf, Arc<str>> {
    let known = folder_choices(saved).into_iter();
    known.map(|known| (known.path, known.name)).collect()
}

fn order(card: &Card, record: &Record) -> (Column, Reverse<u64>, u64, u64) {
    let (latest, oldest) = match card.column {
        Column::Done => (record.since, 0),
        Column::Waiting | Column::Working | Column::NeedsYou => (0, record.since),
    };
    (card.column, Reverse(latest), oldest, record.id.0)
}

impl Desk {
    fn board_card(&self, record: &Record) -> Option<Card> {
        self.card(record).filter(|_| record.is_listed())
    }

    pub(in crate::desk) fn has_new_card(&self, thread: ThreadId) -> bool {
        let is_on = self.store.saved().apparatus.is_on;
        let card = || {
            let record = self.store.thread(thread)?;
            self.board_card(record)
        };
        self.has_new_column(thread) || is_on && self.listing.cards.get(&thread) != card().as_ref()
    }

    pub(in crate::desk) fn follow_held(&mut self, thread: ThreadId) {
        let Some(holds) = self.talks.get(&thread).map(Talk::holds_message) else {
            self.listing.held.remove(&thread);
            return;
        };
        let before = self.listing.held.insert(thread, holds);
        let Some(record) = self.store.thread(thread) else {
            return;
        };
        let held_before = before.unwrap_or(!record.unsent.queue.is_empty());
        if holds && !held_before && record.standing == Standing::Done {
            self.write_down(thread, |record| record.standing = Standing::Reply);
        }
    }

    pub(in crate::desk) fn make_board(&mut self) {
        let saved = self.store.saved();
        if !saved.apparatus.is_on {
            self.listing.cards = BTreeMap::new();
            self.listing.board = Arc::default();
            return;
        }
        let records: HashMap<ThreadId, &Record> = saved
            .threads
            .iter()
            .map(|record| (record.id, record))
            .collect();
        let (above, names) = (above_listed(&records), names(saved));
        let cards = saved.threads.iter();
        let mut cards: Vec<(&Record, Card)> = cards
            .filter_map(|record| Some((record, self.board_card(record)?)))
            .collect();
        cards.sort_by_key(|(record, card)| order(card, record));
        let parent_of = |record: &Record| records.get(&record.parent?).copied();
        let name_of = |folder: &Path| match names.get(folder) {
            Some(name) => name.to_string(),
            None => folder_name(folder).to_string(),
        };
        let shown = cards.iter().map(|(record, card)| BoardCard {
            thread: record.id.0,
            column: card.column.into(),
            label: card.label.map(BoardLabel::from),
            line: card.line.clone(),
            title: title_of(record).to_string(),
            folder: name_of(&record.folder),
            parent: parent_of(record).map(|parent| title_of(parent).to_string()),
            can_settle: card.column != Column::Working && !self.is_active(record.id),
            asks_to_settle: above.contains(&record.id),
            has_done: card.label.is_some_and(Label::can_end),
            can_drop: card.label.is_some_and(|label| label.can_drop(record)),
        });
        let shown = Arc::new(shown.collect());
        let cards = cards.into_iter().map(|(record, card)| (record.id, card));
        let cards = cards.collect();
        self.listing.board = shown;
        self.listing.cards = cards;
    }
}
