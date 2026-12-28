use std::path::PathBuf;

use super::Talk;
use super::files::Files;
use crate::thread::opening::Picked;

impl Talk {
    pub fn start_over(&mut self, picked: Picked) {
        self.thread.wants(picked);
        self.leave();
        self.begin_anew();
    }

    pub fn move_to(&mut self, folder: PathBuf, picked: Picked) {
        self.thread.wants(picked);
        self.leave();
        self.folder = folder;
        self.files = Files::default();
        self.begin_anew();
    }

    fn begin_anew(&mut self) {
        self.kept_offer = None;
        self.read_offers();
        if !self.unsent_text().is_empty() {
            self.wake();
        }
        self.unsent_changed();
    }
}
