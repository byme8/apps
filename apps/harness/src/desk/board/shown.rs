use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use super::cards::{Card, Column, Label};
use super::folding::{Records, holder_of, with_own_card};
use super::going::words_of_go;
use super::lanes::{FolderNames, Grouping, name_of_folder, sort_by_lane};
use super::risks::risk_in;
use crate::desk::Desk;
use crate::desk::talk::Talk;
use crate::link::around::board::{BoardBelow, BoardCard, BoardColumn, BoardLabel, BoardLanes};
use crate::list::model::{folder_choices, folder_name, title_of};
use crate::store::record::{Record, Saved};
use crate::thread::ThreadId;

const ASKS_FIRST: &str = "Asks first";

impl From<Column> for BoardColumn {
    fn from(column: Column) -> Self {
        match column {
            Column::Ready => Self::Ready,
            Column::Working => Self::Working,
            Column::NeedsYou => Self::NeedsYou,
            Column::Parked => Self::Parked,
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
            Label::Failed => Self::Failed,
            Label::Decide => Self::Decide,
            Label::Check => Self::Check,
            Label::Reply => Self::Reply,
            Label::Stopped => Self::Stopped,
            Label::Waiting => Self::Waiting,
        }
    }
}

fn above_listed(records: &Records) -> HashSet<ThreadId> {
    let mut above = HashSet::new();
    for record in records.values().filter(|record| record.is_listed()) {
        let mut next = record.parent;
        while let Some(parent) = next.filter(|parent| above.insert(*parent)) {
            next = records.get(&parent).and_then(|record| record.parent);
        }
    }
    above
}

fn names(saved: &Saved) -> FolderNames {
    let known = folder_choices(saved).into_iter();
    known.map(|known| (known.path, known.name)).collect()
}

fn order(card: &Card, record: &Record) -> (Column, Reverse<u64>, u64, u64) {
    let (latest, oldest) = match card.column {
        Column::Done => (record.since, 0),
        _ => (0, record.since),
    };
    (card.column, Reverse(latest), oldest, record.id.0)
}

fn below_of(record: &Record, card: &Card) -> BoardBelow {
    BoardBelow {
        thread: record.id.0,
        title: title_of(record).to_string(),
        column: card.column.into(),
        label: card.label.map(BoardLabel::from),
    }
}

fn risk_of(record: &Record, card: &Card) -> Option<String> {
    let told = || {
        let told = risk_in(&record.line);
        told.or_else(|| record.placing.is_risky.then_some(ASKS_FIRST))
    };
    let told = (card.column == Column::Ready).then(told).flatten()?;
    Some(told.to_string())
}

struct Around {
    board: Option<String>,
    folder: String,
    parent: Option<String>,
    below: Vec<BoardBelow>,
    asks_to_settle: bool,
}

impl Desk {
    fn drawn(&self, record: &Record, card: &Card, around: Around) -> BoardCard {
        BoardCard {
            thread: record.id.0,
            column: card.column.into(),
            label: card.label.map(BoardLabel::from),
            line: card.line.clone(),
            progress: record.placing.progress.clone(),
            risk: risk_of(record, card),
            title: title_of(record).to_string(),
            board: around.board,
            folder: around.folder,
            parent: around.parent,
            forked_from: self.forked_from(record),
            no_fork: self.why_no_fork(record),
            used: record.used,
            below: around.below,
            can_settle: !card.works() && !self.is_active(record.id),
            asks_to_settle: around.asks_to_settle,
            can_move: card.can_move,
            can_be_ready: card.can_move && record.has_talked,
            can_start: card.label == Some(Label::Waiting)
                && !self
                    .talks
                    .get(&record.id)
                    .is_some_and(Talk::starts_after_edit),
            go: (card.column == Column::Ready && record.has_talked)
                .then(|| words_of_go(record).to_string()),
        }
    }

    pub(super) fn task_shown(&self, thread: ThreadId) -> Option<BoardCard> {
        let record = self.store.thread(thread)?;
        let card = self.board_card(record).filter(|_| record.task.is_some())?;
        let around = Around {
            board: None,
            folder: folder_name(&record.folder).to_string(),
            parent: None,
            below: Vec::new(),
            asks_to_settle: !self.store.saved().listed_below(thread).is_empty(),
        };
        Some(BoardCard {
            can_be_ready: false,
            go: None,
            ..self.drawn(record, &card, around)
        })
    }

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

    pub(in crate::desk) fn make_board(&mut self) {
        let saved = self.store.saved();
        if !saved.apparatus.is_on {
            self.listing.cards = BTreeMap::new();
            self.listing.board = Arc::default();
            self.listing.folded = Vec::new();
            self.listing.lanes = Arc::new(BoardLanes::default());
            self.drop_old_ask();
            return;
        }
        let threads = saved.threads.iter();
        let records: Records = threads.map(|record| (record.id, record)).collect();
        let cards = saved.threads.iter();
        let mut cards: Vec<(&Record, Card)> = cards
            .filter_map(|record| Some((record, self.board_card(record)?)))
            .collect();
        cards.sort_by_key(|(record, card)| order(card, record));
        let own = with_own_card(&records, &cards);
        let mut below: HashMap<ThreadId, Vec<BoardBelow>> = HashMap::new();
        for (record, card) in cards.iter().filter(|(record, _)| !own.contains(&record.id)) {
            if let Some(holder) = holder_of(&records, &own, record.id) {
                below
                    .entry(holder)
                    .or_default()
                    .push(below_of(record, card));
            }
        }
        let (above, names) = (above_listed(&records), names(saved));
        let mut grouping = Grouping::of(saved, &names);
        let (mut shown, folded): (Vec<BoardCard>, _) = cards
            .iter()
            .map(|(record, card)| {
                let parent = record.parent.and_then(|parent| records.get(&parent));
                let is_own = own.contains(&record.id);
                let holder = (!is_own).then(|| holder_of(&records, &own, record.id));
                let holder = holder.flatten().and_then(|holder| records.get(&holder));
                let board = grouping.board_of(holder.unwrap_or(record));
                let around = Around {
                    board,
                    folder: if grouping.is_by_project() {
                        String::new()
                    } else {
                        name_of_folder(&names, record)
                    },
                    parent: parent.map(|parent| title_of(parent).to_string()),
                    below: below.remove(&record.id).unwrap_or_default(),
                    asks_to_settle: above.contains(&record.id),
                };
                self.drawn(record, card, around)
            })
            .partition(|card| own.contains(&ThreadId(card.thread)));
        let cards = cards.into_iter().map(|(record, card)| (record.id, card));
        let cards = cards.collect();
        let lanes = self.make_lanes(grouping.into_lanes());
        sort_by_lane(&mut shown, &lanes.lanes);
        self.listing.lanes = Arc::new(lanes);
        self.listing.board = Arc::new(shown);
        self.listing.folded = folded;
        self.listing.cards = cards;
        self.drop_old_ask();
    }

    pub(super) fn card_shown(&self, thread: ThreadId) -> Option<BoardCard> {
        let mut cards = self.listing.board.iter().chain(&self.listing.folded);
        cards.find(|card| card.thread == thread.0).cloned()
    }
}
