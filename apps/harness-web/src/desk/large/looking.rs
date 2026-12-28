use super::opened::{Open, What};
use super::seen::{NO_COPY, Seen, Told};
use crate::desk::{Desk, Note, WindowName, aside};
use crate::link::around::large::View;
use crate::pages::open::Asked;
use crate::pages::open::eyes::Eyes;
use crate::pages::open::follow::{Found, follow};
use crate::pages::site::check::check;
use crate::thread::ThreadId;

impl Desk {
    pub(super) fn look_at(&self, window: WindowName, open: &mut Open) {
        let (number, round) = (open.number, open.round);
        let inbox = self.inbox.clone();
        let tell = move |what| {
            let seen = Seen { round, what };
            let _ = inbox.send(Note::Large {
                window,
                number,
                seen,
            });
        };
        let (source, copy) = match &open.what {
            What::Site(site) => {
                let site = site.clone();
                aside("harness-site", move || tell(Told::Site(check(&site))));
                return;
            }
            What::Page { source: None, copy } => {
                open.view = match self.shelf.address_of(copy) {
                    Some(address) => View::Document {
                        address,
                        note: None,
                    },
                    None => View::Refused {
                        text: NO_COPY.into(),
                        url: None,
                    },
                };
                return;
            }
            What::Page {
                source: Some(source),
                copy,
            } => (source.clone(), Some(copy.clone())),
            What::File { path } => (path.clone(), None),
        };
        let folder = self.folder_of(ThreadId(open.scope.thread));
        let asked = Asked {
            source,
            folder: folder.unwrap_or_default(),
            copy,
        };
        let (path, tell) = (asked.path(), move |found: Found| tell(Told::File(found)));
        let mut eyes = Eyes::new(asked, self.shelf.clone(), open.stop.clone(), tell);
        aside("harness-follow", move || follow(&mut eyes, &path));
    }
}
