use super::cards::Column;
use crate::desk::{Desk, WindowName};
use crate::link::around::board::BoardPlace;
use crate::store::now;
use crate::store::record::Record;
use crate::store::standing::{PlacedBy, Standing};
use crate::thread::ThreadId;

fn meant(to: BoardPlace) -> (Column, Standing) {
    match to {
        BoardPlace::Ready => (Column::Ready, Standing::Ready),
        BoardPlace::NeedsYou => (Column::NeedsYou, Standing::Decide),
        BoardPlace::Parked => (Column::Parked, Standing::Parked),
        BoardPlace::Done => (Column::Done, Standing::Done),
    }
}

pub(super) fn put(record: &mut Record, standing: Standing) {
    record.standing = standing;
    record.since = now();
    record.placing.placed_by = Some(PlacedBy::User);
}

impl Desk {
    pub(super) fn move_card(&mut self, name: WindowName, thread: ThreadId, to: BoardPlace) {
        let is_on = self.store.saved().apparatus.is_on;
        if self.leaving.is_some() || !is_on && to != BoardPlace::Done {
            return;
        }
        self.save_unsent(thread);
        let record = self.store.thread(thread);
        let Some(record) = record.filter(|record| record.is_listed()) else {
            return;
        };
        let (column, standing) = meant(to);
        let can_be_there = record.has_talked || to != BoardPlace::Ready;
        let card = self.card(record);
        let can_move = card.is_some_and(|card| card.can_move && card.column != column);
        if !can_move || !can_be_there {
            return;
        }
        let next = (to == BoardPlace::Done).then(|| self.after(name, &[thread]));
        if standing == Standing::Done {
            self.mark_done(thread);
        } else {
            self.write_down(thread, |record| put(record, standing));
        }
        self.go_to_next(name, next.flatten());
    }
}
