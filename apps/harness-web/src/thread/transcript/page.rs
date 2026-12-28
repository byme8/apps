use std::path::PathBuf;

use super::entry::Content;
use super::{Transcript, find};
use crate::thread::Thread;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub title: String,
    pub height: u32,
    pub source: Option<PathBuf>,
}

impl Page {
    pub fn line(&self) -> String {
        let title = &self.title;
        match &self.source {
            Some(source) => format!("Page: \u{201C}{title}\u{201D} ({})", source.display()),
            None => format!("Page: \u{201C}{title}\u{201D}"),
        }
    }
}

impl Transcript {
    pub fn reserve(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    pub fn show_page(&mut self, key: u64, page: Page) {
        let entry = self.entry(key, Content::Page(page));
        self.put(entry);
    }

    pub fn measured(&mut self, key: u64, height: u32) -> bool {
        let Ok(at) = find(&self.entries, key) else {
            return false;
        };
        let Content::Page(page) = &mut self.entries[at].content else {
            return false;
        };
        let is_new = page.height != height;
        if is_new {
            page.height = height;
            self.ledger.touched(key);
        }
        is_new
    }
}

impl Thread {
    pub fn reserve_page(&mut self) -> u64 {
        self.transcript.reserve()
    }

    pub fn show_page(&mut self, key: u64, page: Page) {
        self.transcript.show_page(key, page);
    }

    pub fn page_measured(&mut self, key: u64, height: u32) -> bool {
        self.transcript.measured(key, height)
    }
}
