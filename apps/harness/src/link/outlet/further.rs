#[cfg(test)]
mod tests;

use super::Send;
use super::console;
use super::numbered::Numbered;
use super::only::Only;
use crate::link::beside::settings::Settings;
use crate::link::change::{Appearance, Change};

pub enum Shows<'a> {
    Settings(&'a Settings),
    Console(&'a console::Console),
}

pub struct Further {
    numbered: Numbered,
    appearance: Only<Appearance>,
    settings: Only<Settings>,
    console: console::Sent,
}

impl Further {
    pub fn new(send: Send) -> Self {
        Self {
            numbered: Numbered::new(send),
            appearance: Only::default(),
            settings: Only::default(),
            console: console::Sent::default(),
        }
    }

    pub fn show_all_again(&mut self) {
        self.numbered.show_all_again();
    }

    pub fn show(&mut self, appearance: Appearance, shows: &Shows) -> bool {
        let whole = self.numbered.takes_whole();
        if whole {
            self.appearance = Only::default();
            self.settings = Only::default();
            self.console = console::Sent::default();
        }
        let appearance = self.appearance.changed(&appearance);
        let appearance = appearance.map(|appearance| Change::Appearance { appearance });
        let mut changes: Vec<Change> = appearance.into_iter().collect();
        match shows {
            Shows::Settings(settings) => {
                let settings = self.settings.changed(settings);
                changes.extend(settings.map(|settings| Change::Settings { settings }));
            }
            Shows::Console(console) => {
                let console = self.console.changes(console).into_iter();
                changes.extend(console.map(|change| Change::Console { change }));
            }
        }
        changes.is_empty() || self.numbered.batch(whole, changes)
    }
}
