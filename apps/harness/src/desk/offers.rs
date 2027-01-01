use std::path::Path;

use super::Desk;
use crate::server::command::Command;
use crate::server::event::ConfigOption;
use crate::store::conversation::NO_FOLDER;
use crate::thread::opening::offer::{Offer, without_values};

impl Desk {
    pub(super) fn ask_offers(&self) {
        let Some(connection) = &self.connection else {
            return;
        };
        for harness in self.harnesses.iter().filter(|harness| harness.is_ready()) {
            connection.send(Command::Offer {
                harness: harness.id.clone(),
            });
        }
    }

    pub(super) fn offer_told(&mut self, harness: &str, options: Vec<ConfigOption>) {
        if options.is_empty() {
            return;
        }
        let offer = Offer {
            options: without_values(options),
            commands: Vec::new(),
        };
        let conversations = self.store.conversations();
        conversations.keep_offer(harness, Path::new(NO_FOLDER), offer);
        self.with_each_talk(|talk| talk.read_offers());
    }
}
