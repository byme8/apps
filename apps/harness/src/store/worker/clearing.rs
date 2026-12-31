use std::time::{Duration, Instant};

use rust_database::Result;

use super::{Storage, Worker};
use crate::store::conversation::FILE;
use crate::store::list::Listed;
use crate::store::removal;
use crate::store::trouble::Doing;
use crate::store::upkeep::{Next, Upkeep};

impl Worker {
    pub(super) fn clean_up(&mut self, listed: Listed) {
        self.trouble.set_doing(Some(Doing::Erasing));
        self.stored = listed.stored;
        if listed.must_shrink {
            self.upkeep.removed();
        }
        for thread in listed.removed {
            self.erasing.add(thread);
        }
        if let Storage::Open(open) = &self.storage {
            for draft in listed.empty {
                if removal::mark(open, draft.0, &[]).unwrap_or(false) {
                    self.erasing.add(draft);
                    self.upkeep.removed();
                }
            }
        }
        self.forgotten.extend(self.erasing.threads());
        self.upkeep.forget_soon();
        if let Err(e) = self.clear_all() {
            self.fail(&e.to_string());
        }
        self.trouble.set_doing(None);
    }

    fn clear_all(&mut self) -> Result<()> {
        while !self.demand.is_leaving() {
            if self.upkeep.must_forget() {
                self.forget_some()?;
            } else if self.erasing.is_due() {
                self.erase_some()?;
            } else if self.upkeep.holds_removed() {
                let demand = self.demand.clone();
                return self.shrink(|| !demand.is_leaving());
            } else {
                break;
            }
        }
        Ok(())
    }

    pub(super) fn upkeep_pause(&self) -> Option<Duration> {
        match self.upkeep.next(self.erasing.has_text()) {
            Next::Nothing => None,
            Next::Wait(left) => Some(left),
            Next::Forget | Next::Measure | Next::Shrink => Some(Duration::ZERO),
        }
    }

    pub(super) fn tidy_some(&mut self) -> Result<()> {
        if self.erasing.is_due() && !self.upkeep.must_forget() {
            return self.erase_some();
        }
        match self.upkeep.next(self.erasing.has_text()) {
            Next::Nothing | Next::Wait(_) => self.forget_old_scripts(),
            Next::Forget => self.forget_some(),
            Next::Measure => self.measure(),
            Next::Shrink => {
                let demand = self.demand.clone();
                self.shrink(|| !demand.is_pressing())
            }
        }
    }

    fn erase_some(&mut self) -> Result<()> {
        let Storage::Open(open) = &self.storage else {
            return Ok(());
        };
        let erased = self.erasing.step(open, &self.folder, &self.trouble);
        self.upkeep.wrote(open.tally.take());
        self.upkeep.forget_soon();
        erased
    }

    pub(super) fn forget_some(&mut self) -> Result<()> {
        let Storage::Open(open) = &self.storage else {
            return Ok(());
        };
        let newest = open.view()?.revision();
        let next = open.db.floor()?.saturating_add(self.upkeep.stride());
        let until = newest.min(next);
        let started = Instant::now();
        open.db.forget_before(until)?;
        self.upkeep.forgot(started.elapsed(), until == newest);
        Ok(())
    }

    fn length(&self) -> Result<u64> {
        Ok(std::fs::metadata(self.folder.join(FILE))?.len())
    }

    fn measure(&mut self) -> Result<()> {
        let length = self.length()?;
        let Storage::Open(open) = &self.storage else {
            return Ok(());
        };
        let free = if Upkeep::is_measurable(length) {
            open.db.free_bytes()?
        } else {
            0
        };
        self.upkeep.measured(free, length);
        Ok(())
    }

    fn shrink(&mut self, go_on: impl Fn() -> bool) -> Result<()> {
        let Storage::Open(open) = &self.storage else {
            return Ok(());
        };
        match open.db.shrink_while(go_on) {
            Ok(Some(_)) => {
                removal::is_shrunk(open)?;
                self.upkeep.wrote(open.tally.take());
                self.upkeep.shrank();
                self.trouble.set_unshrunk(None);
            }
            Ok(None) => self.upkeep.put_off(),
            Err(e) => {
                self.upkeep.put_off();
                if self.upkeep.holds_removed() {
                    let e = e.to_string();
                    let e = e.trim_end_matches('.');
                    self.trouble.set_unshrunk(Some(format!(
                        "Removed text is still in {FILE}: {e}. Harness tries again."
                    )));
                }
            }
        }
        Ok(())
    }
}
