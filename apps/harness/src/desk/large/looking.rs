use super::opened::{Open, What};
use super::seen::{Seen, Told};
use crate::desk::{Desk, Note, WindowName, aside};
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
        match &mut open.what {
            What::Site(open) => {
                let site = open.site.clone();
                aside("harness-site", move || tell(Told::Site(check(&site))));
            }
            What::Page(page) => {
                let folder = self.folder_of(ThreadId(open.scope.thread));
                page.look(folder.unwrap_or_default(), move |found| {
                    tell(Told::File(found));
                });
            }
        }
    }
}
