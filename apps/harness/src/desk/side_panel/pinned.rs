use std::path::PathBuf;

use flume::Sender;

use super::content::Content;
use super::reading::{Heard, Told};
use super::trail::What;
use crate::desk::{Desk, Note};
use crate::link::around::side_panel::{SideShown, SideView};
use crate::pages::open::Reading;
use crate::pages::open::follow::Found;
use crate::pages::open::view::{PageView, Sight, Subject};
use crate::pages::serve::Shelf;
use crate::store::pages::PageFile;
use crate::thread::ThreadId;
use crate::thread::pins;
use crate::thread::transcript;

pub const NOT_PINNED: &str = "This is no longer pinned.";

pub enum Pinned {
    Unread,
    Gone,
    Page(Pin),
}

pub struct Pin {
    name: String,
    entry: u64,
    source: Option<PathBuf>,
    copy: PathBuf,
}

pub struct Looking {
    pub place: (ThreadId, u32),
    pub folder: PathBuf,
    pub shelf: Shelf,
    pub inbox: Sender<Note>,
}

pub struct PinnedPage {
    entry: u64,
    round: u32,
    view: PageView,
}

impl Desk {
    pub(super) fn pinned_page(&self, thread: ThreadId) -> Pinned {
        let Some(pins) = self.pins_of(thread) else {
            return Pinned::Unread;
        };
        let panel = self.side_panels.0.get(&thread);
        let step = panel.and_then(|panel| panel.trail.shown());
        let pin = match step.map(|step| &step.what) {
            Some(What::Page { name }) => pins.named(&name.0),
            _ => None,
        };
        let Some((pin, pins::What::Page { entry })) = pin.map(|pin| (pin, &pin.what)) else {
            return Pinned::Gone;
        };
        let entry = *entry;
        let talk = self.talks.get(&thread);
        let shown = talk.and_then(|talk| talk.entry_in(None, entry));
        let source = match shown.map(|entry| &entry.content) {
            Some(transcript::Content::Page(page)) => page.source.clone(),
            _ => None,
        };
        Pinned::Page(Pin {
            name: pin.name.clone(),
            entry,
            source,
            copy: PageFile { thread, entry }.path(self.store.folder()),
        })
    }
}

impl Content {
    pub fn rest(&mut self) {
        self.following = None;
        if let Some(page) = &self.page {
            page.view.rest();
        }
    }

    pub fn follow_pin(&mut self, pinned: Pinned, looking: Looking) {
        match pinned {
            Pinned::Unread => {}
            Pinned::Gone => self.lose_pin(),
            Pinned::Page(pin) => self.show_pin(pin, looking),
        }
    }

    pub fn hear_page(&mut self, round: u32, found: Found<Reading>) {
        if let Some(page) = self.page.as_mut().filter(|page| page.round == round) {
            page.view.hear(found);
            self.draw_page();
        }
    }

    fn lose_pin(&mut self) {
        self.page = None;
        if let SideShown::Page { entry, path, .. } = &mut self.shown {
            (*entry, *path) = (None, None);
        }
        self.refuse(NOT_PINNED.into());
    }

    fn show_pin(&mut self, pin: Pin, looking: Looking) {
        let Pin {
            name,
            entry,
            source,
            copy,
        } = pin;
        self.shown = SideShown::Page {
            name: name.clone(),
            entry: Some(entry),
            path: source.as_ref().map(|source| source.display().to_string()),
        };
        let known = self.page.take();
        let is_known = known.as_ref().is_some_and(|page| page.entry == entry);
        let mut view = match known {
            Some(page) if is_known && !page.view.is_resting() => {
                self.page = Some(page);
                return;
            }
            Some(mut page) => {
                page.view.turn_to(source, copy);
                page.view
            }
            None => {
                self.view = SideView::Waiting {
                    text: format!("Opening {name}"),
                };
                let copy = Some(copy);
                PageView::new(Subject { source, copy }, looking.shelf)
            }
        };
        let (thread, round) = looking.place;
        let inbox = looking.inbox;
        view.look(looking.folder, move |found| {
            let _ = inbox.send(Note::SidePanel(Heard {
                thread,
                round,
                found: Told::Page(found),
            }));
        });
        self.page = Some(PinnedPage { entry, round, view });
        self.draw_page();
    }

    fn draw_page(&mut self) {
        let Some(page) = &self.page else {
            return;
        };
        match page.view.sight().clone() {
            Sight::Waiting => {}
            Sight::Document { address, note } => {
                let note = note.map(str::to_string);
                self.view = SideView::Document { address, note };
            }
            Sight::Refused(text) => self.refuse(text),
        }
    }
}
