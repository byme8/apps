use crate::link::around::large::{Large, View};
use crate::link::scope::Scope;
use crate::pages::open::keys::Keys;
use crate::pages::open::view::{PageView, Sight};
use crate::pages::serve::Shelf;
use crate::pages::site::Site;

pub struct Open {
    pub number: u32,
    pub scope: Scope,
    pub title: String,
    pub what: What,
    pub round: u32,
}

pub enum What {
    Page(PageView),
    Site(OpenSite),
}

pub struct OpenSite {
    pub site: Site,
    pub view: View,
    pub keys: Keys,
}

fn waiting(site: &Site) -> View {
    View::Waiting {
        text: format!("Waiting for {}", site.name()),
    }
}

impl OpenSite {
    pub fn new(site: Site, shelf: Shelf) -> Self {
        Self {
            view: waiting(&site),
            site,
            keys: Keys::on(shelf),
        }
    }

    fn begin_again(&mut self) {
        self.keys.close_all();
        self.view = waiting(&self.site);
    }
}

impl Open {
    pub fn begin_again(&mut self) {
        self.round += 1;
        if let What::Site(open) = &mut self.what {
            open.begin_again();
        }
    }

    fn view(&self) -> View {
        let page = match &self.what {
            What::Page(page) => page,
            What::Site(open) => return open.view.clone(),
        };
        match page.sight().clone() {
            Sight::Waiting => View::Waiting {
                text: format!("Opening {}", self.title),
            },
            Sight::Document { address, note } => View::Document {
                address,
                note: note.map(str::to_string),
            },
            Sight::Refused(text) => View::Refused { text, url: None },
        }
    }

    pub fn large(&self) -> Large {
        let path = match &self.what {
            What::Page(page) => page.source(),
            What::Site(_) => None,
        };
        Large {
            number: self.number,
            thread: self.scope.thread,
            title: self.title.clone(),
            path: path.map(|path| path.display().to_string()),
            view: self.view(),
        }
    }
}
