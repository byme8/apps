use super::opened::{Open, What};
use crate::link::around::large::View;
use crate::pages::open::Reading;
use crate::pages::open::follow::Found;
use crate::pages::serve::Shelf;
use crate::pages::site::check::Checked;

const CHANGED: &str = "Changed since it was shown";
const SHOWN_COPY: &str = "The file is gone. This is the page as it was shown.";
const LAST_VERSION: &str = "The file is gone. This is its last version.";
pub const NO_COPY: &str = "This page is no longer on disk";

pub struct Seen {
    pub round: u32,
    pub what: Told,
}

pub enum Told {
    File(Found<Reading>),
    Site(Checked),
}

fn refused(text: String) -> View {
    View::Refused { text, url: None }
}

impl Open {
    pub fn see(&mut self, seen: Seen, shelf: &Shelf) {
        if seen.round != self.round {
            return;
        }
        self.view = match seen.what {
            Told::File(Found::Read(reading)) => self.read(*reading, shelf),
            Told::File(Found::Gone) => self.gone(shelf),
            Told::File(Found::Refused(text)) => refused(text),
            Told::Site(checked) => self.checked(checked, shelf),
        };
    }

    fn read(&mut self, reading: Reading, shelf: &Shelf) -> View {
        let Some((key, address)) = shelf.open_live(reading.live) else {
            return self.gone(shelf);
        };
        self.keys.add(key);
        View::Document {
            address,
            note: reading.is_changed.then(|| CHANGED.into()),
        }
    }

    fn gone(&self, shelf: &Shelf) -> View {
        match (&self.what, &self.view) {
            (What::Page { copy, .. }, _) => match shelf.address_of(copy) {
                Some(address) => View::Document {
                    address,
                    note: Some(SHOWN_COPY.into()),
                },
                None => refused(NO_COPY.into()),
            },
            (_, View::Document { address, .. }) => View::Document {
                address: address.clone(),
                note: Some(LAST_VERSION.into()),
            },
            (What::File { path }, _) => refused(format!("{} was not found.", path.display())),
            (What::Site(_), view) => view.clone(),
        }
    }

    fn checked(&mut self, checked: Checked, shelf: &Shelf) -> View {
        let What::Site(site) = &self.what else {
            return self.view.clone();
        };
        let url = site.url().to_string();
        let shown = match checked {
            Checked::Shown => shelf.open_site(site.clone()),
            Checked::Refused(text) => {
                return View::Refused {
                    text,
                    url: Some(url),
                };
            }
        };
        match shown {
            Some((key, address)) => {
                self.keys.add(key);
                View::Site { url, address }
            }
            None => refused(String::new()),
        }
    }
}
