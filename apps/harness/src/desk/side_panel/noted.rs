use super::content::Content;
use super::pinned::NOT_PINNED;
use crate::link::around::side_panel::SideShown;
use crate::thread::pins::{Pin, What};

impl Content {
    pub fn follow_note(&mut self, pin: Option<&Pin>, revision: u32) {
        let note = pin.and_then(|pin| match &pin.what {
            What::Note { text, .. } => Some((pin, text)),
            What::Page { .. } => None,
        });
        let SideShown::Note {
            name,
            entry,
            is_pinned,
        } = &mut self.shown
        else {
            return;
        };
        *is_pinned = note.is_some();
        let Some((pin, text)) = note else {
            *entry = None;
            self.refuse(NOT_PINNED.into());
            return;
        };
        name.clone_from(&pin.name);
        *entry = pin.entry();
        self.show(text, Vec::new(), revision);
    }
}
