use super::opened::{Open, OpenSite, What};
use crate::link::around::large::View;
use crate::pages::open::Reading;
use crate::pages::open::follow::Found;
use crate::pages::site::check::Checked;

pub struct Seen {
    pub round: u32,
    pub what: Told,
}

pub enum Told {
    File(Found<Reading>),
    Site(Checked),
}

impl Open {
    pub fn see(&mut self, seen: Seen) {
        if seen.round != self.round {
            return;
        }
        match (&mut self.what, seen.what) {
            (What::Page(page), Told::File(found)) => page.hear(found),
            (What::Site(open), Told::Site(checked)) => open.view = open.checked(checked),
            _ => {}
        }
    }
}

impl OpenSite {
    fn checked(&mut self, checked: Checked) -> View {
        let url = self.site.url().to_string();
        let shown = match checked {
            Checked::Shown => self.keys.shelf.open_site(self.site.clone()),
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
            None => View::Refused {
                text: String::new(),
                url: None,
            },
        }
    }
}
