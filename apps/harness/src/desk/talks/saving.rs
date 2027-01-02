use crate::desk::Desk;
use crate::desk::timers::Purpose;
use crate::store::record::Record;
use crate::thread::ThreadId;

impl Desk {
    pub(in crate::desk) fn write_down(&mut self, thread: ThreadId, edit: impl FnOnce(&mut Record)) {
        self.store.edit(thread, edit);
    }

    pub(in crate::desk) fn save_unsent(&mut self, thread: ThreadId) {
        self.timers.clear(Purpose::SaveUnsent(thread));
        let Some(talk) = self.talks.get(&thread) else {
            return;
        };
        let unsent = talk.unsent();
        let is_returned = talk.written().is_back;
        let apparatus = self.store.saved().apparatus;
        if apparatus.main == Some(thread) && apparatus.is_returned != is_returned {
            self.store
                .change(|saved| saved.apparatus.is_returned = is_returned);
        }
        let record = self.store.thread(thread);
        if record.is_some_and(|record| record.unsent != unsent) {
            self.store.edit(thread, |record| record.unsent = unsent);
        }
    }

    pub(in crate::desk) fn save_now(&mut self, thread: ThreadId) {
        self.save_unsent(thread);
        if let Some(talk) = self.talks.get_mut(&thread) {
            talk.save();
            self.timers.clear(Purpose::SaveTalk(thread));
        }
    }

    pub(in crate::desk) fn holds_text(&self, thread: ThreadId) -> bool {
        match self.talks.get(&thread) {
            Some(talk) => !talk.unsent().is_empty(),
            None => {
                let record = self.store.thread(thread);
                record.is_some_and(|record| !record.unsent.is_empty())
            }
        }
    }
}
