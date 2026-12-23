use super::{Storage, Worker};
use crate::store::conversation;
use crate::store::database::Wanted;
use crate::thread::ThreadId;
use crate::thread::opening::offer::Offer;
use crate::thread::transcript::kept::Kept;

impl Worker {
    pub(super) fn read_offer(&self, wanted: &Wanted) -> Option<Offer> {
        let Wanted { harness, folder } = wanted;
        let mut own = self.queue.offers().filter(|old| old.harness == *harness);
        let newest = own.clone().next_back();
        if let Some(of_folder) = own.find(|old| old.folder == *folder) {
            return Some(of_folder.offer.clone());
        }
        let view = match &self.storage {
            Storage::Open(open) => open.view().ok(),
            Storage::Off | Storage::Shut(_) => None,
        };
        let stored = view.and_then(|view| {
            conversation::read_offer(&view, harness, folder)
                .ok()
                .flatten()
        });
        stored.or_else(|| newest.map(|newest| newest.offer.clone().without_commands()))
    }

    pub(super) fn read(&self, thread: ThreadId, wanted: &Wanted) -> Result<Kept, String> {
        let mut kept = match &self.storage {
            Storage::Open(open) => {
                let view = open.view().map_err(|e| e.to_string())?;
                let kept = conversation::read(&view, thread.0, &wanted.harness);
                kept.map_err(|e| e.to_string())?
            }
            Storage::Shut(e) if self.stored.contains(&thread) => return Err(e.clone()),
            Storage::Off | Storage::Shut(_) => Kept::default(),
        };
        kept.offer = self.read_offer(wanted);
        for save in self.queue.saves_of(thread) {
            conversation::replay(&mut kept, save);
        }
        Ok(kept)
    }
}
