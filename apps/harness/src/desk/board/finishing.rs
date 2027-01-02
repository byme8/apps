use crate::desk::Desk;
use crate::store::standing::Standing;
use crate::thread::ThreadId;

impl Desk {
    pub(super) fn mark_as_done(&mut self, thread: ThreadId) {
        self.save_unsent(thread);
        let record = self.store.thread(thread);
        let Some(record) = record.filter(|record| record.is_listed()) else {
            return;
        };
        let label = self.card(record).and_then(|card| card.label);
        if label.is_some_and(|label| label.can_drop(record)) {
            self.write_down(thread, |record| record.standing = Standing::Done);
        }
    }
}
