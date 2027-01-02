mod files;
mod sites;

use std::fs;
use std::time::Instant;

use super::{LONGEST_WAIT, MAIN, Room};
use crate::link::around::large::{Large, View};
use crate::link::intent::Intent;
use crate::server::harness_call::{HarnessCall, ShownPage};
use crate::thread::ThreadId;
use crate::thread::transcript::Content;

impl Room {
    fn large(&self) -> Option<Large> {
        self.desk.large_of(self.desk.window(MAIN)?)
    }

    fn view(&self) -> View {
        self.large().expect("a large view").view
    }

    fn shown_number(&self) -> u32 {
        self.large().expect("a large view").number
    }

    fn until(&mut self, is_so: impl Fn(&View) -> bool) -> View {
        let end = Instant::now() + LONGEST_WAIT;
        loop {
            let view = self.view();
            if is_so(&view) {
                return view;
            }
            let left = end.saturating_duration_since(Instant::now());
            let note = self.notes.recv_timeout(left);
            self.desk
                .take(note.unwrap_or_else(|_| panic!("still {view:?}")));
        }
    }

    fn until_looked(&mut self) -> View {
        self.until(|view| !matches!(view, View::Waiting { .. }))
    }

    fn until_noted(&mut self, words: &str) -> String {
        let view = self
            .until(|view| matches!(view, View::Document { note: Some(note), .. } if note == words));
        address(&view)
    }

    fn page_text(&self, view: &View) -> Option<String> {
        let address = address(view);
        let answer = self.desk.shelf.answer(address.strip_prefix("page/")?);
        (answer.status == 200).then(|| String::from_utf8_lossy(&answer.body).into_owned())
    }

    fn shows_page(&mut self, path: Option<&str>, html: Option<&str>) -> u64 {
        let page = ShownPage {
            title: "Build time".into(),
            html: html.map(str::to_string),
            path: path.map(str::to_string),
            pin: false,
        };
        self.pump();
        let thread = ThreadId(self.thread());
        self.desk.called(thread, 1, HarnessCall::ShowPage(page));
        let count = self.keys_of_pages().len();
        while self.keys_of_pages().len() == count {
            let note = self.notes.recv_timeout(LONGEST_WAIT).expect("a page");
            self.desk.take(note);
        }
        *self.keys_of_pages().last().expect("a page")
    }

    fn keys_of_pages(&self) -> Vec<u64> {
        let entries = self.talk().thread.transcript().entries().iter();
        let pages = entries.filter(|entry| matches!(entry.content, Content::Page(_)));
        pages.map(|entry| entry.key).collect()
    }

    fn opens_page(&mut self, entry: u64) -> View {
        let thread = self.thread();
        self.intend(Intent::OpenPage { thread, entry });
        self.until_looked()
    }

    fn opens_file(&mut self, path: &str) -> View {
        let (thread, path) = (self.thread(), path.to_string());
        self.intend(Intent::OpenFile { thread, path });
        self.until_looked()
    }

    fn delete(&self, name: &str) {
        fs::remove_file(self.scratch.file(name)).expect("a file of the test's own");
    }
}

fn address(view: &View) -> String {
    match view {
        View::Document { address, .. } | View::Site { address, .. } => address.clone(),
        view => panic!("nothing is shown: {view:?}"),
    }
}

fn note(view: &View) -> Option<&str> {
    match view {
        View::Document { note, .. } => note.as_deref(),
        view => panic!("no document: {view:?}"),
    }
}

fn refused(text: &str) -> View {
    View::Refused {
        text: text.into(),
        url: None,
    }
}
