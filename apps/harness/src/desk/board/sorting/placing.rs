use crate::desk::Desk;
use crate::store::record::Record;
use crate::store::standing::{PlacedBy, Placing, Standing};
use crate::thread::ThreadId;
use crate::thread::sorting::{Place, Sorted};

fn standing_of(place: Place) -> Standing {
    match place {
        Place::Parked => Standing::Parked,
        Place::Decide => Standing::Decide,
        Place::Ready => Standing::Ready,
        Place::Check => Standing::Check,
    }
}

fn place(record: &mut Record, sorted: Sorted) {
    record.standing = standing_of(sorted.place);
    if !sorted.line.is_empty() {
        record.line = sorted.line;
    }
    record.placing = Placing {
        progress: sorted.progress,
        is_risky: sorted.is_risky,
        placed_by: Some(PlacedBy::Model),
        is_cut_off: false,
    };
    record.since = record.used;
}

impl Desk {
    pub(super) fn place_sorted(&mut self, thread: ThreadId, sorted: Option<Sorted>) {
        self.stop_sorting(thread);
        self.sorting.fresh.remove(&thread);
        self.write_down(thread, |record| match sorted {
            Some(sorted) => place(record, sorted),
            None => record.placing.placed_by = Some(PlacedBy::Model),
        });
        self.know_column(thread);
    }
}
