use super::{Storage, Worker};
use crate::store::conversation::{self, NO_FOLDER, Offered};
use crate::store::database::Wanted;
use crate::thread::ThreadId;
use crate::thread::opening::offer::Offer;
use crate::thread::transcript::kept::Kept;

impl Worker {
    pub(super) fn read_offer(&self, wanted: &Wanted) -> Option<Offer> {
        let Wanted { harness, folder } = wanted;
        let waiting = || self.queue.offers().filter(|old| old.harness == *harness);
        let view = match &self.storage {
            Storage::Open(open) => open.view().ok(),
            Storage::Off | Storage::Shut(_) => None,
        };
        let of_folder = |folder: &str| -> Option<Offered> {
            let waiting = waiting().find(|old| old.folder == folder).cloned();
            waiting.or_else(|| {
                let stored = conversation::read_offer(view.as_ref()?, harness, folder);
                stored.ok().flatten()
            })
        };
        let general = of_folder(NO_FOLDER);
        if let Some(own) = of_folder(folder) {
            return Some(own.with_newer_models(general.as_ref()));
        }
        let stored = view.as_ref().and_then(|view| {
            let newest = conversation::newest_offer(view, harness);
            newest.ok().flatten()
        });
        let newest = waiting().cloned().chain(stored).max_by_key(|old| old.at)?;
        Some(
            newest
                .with_newer_models(general.as_ref())
                .without_commands(),
        )
    }

    pub(super) fn read(&self, thread: ThreadId, wanted: &Wanted) -> Result<Kept, String> {
        let mut kept = match &self.storage {
            Storage::Open(open) => {
                let view = open.view().map_err(|e| e.to_string())?;
                let kept = conversation::read(&view, thread.0);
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
