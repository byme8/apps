use std::time::Duration;

use crate::desk::Desk;
use crate::desk::timers::Purpose;

const SAVE_AGAIN: Duration = Duration::from_secs(10);

impl Desk {
    pub(in crate::desk) fn mind_unsaved_sharing(&mut self) {
        let file = self.remote.file.as_ref();
        if file.is_some_and(|file| file.unsaved().is_some()) {
            self.timers.set_once(Purpose::SaveSharing, SAVE_AGAIN);
        } else {
            self.timers.clear(Purpose::SaveSharing);
        }
    }

    pub(in crate::desk) fn save_sharing_again(&mut self) {
        if let Some(file) = &mut self.remote.file {
            file.save_what_is_left();
        }
    }
}
