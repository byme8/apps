mod looking;
mod opened;
pub mod seen;

use std::path::{Path, PathBuf};

use crate::desk::windows::Window;
use crate::desk::{Desk, WindowName};
use crate::link::around::large::Large;
use crate::link::intent::Intent;
use crate::links::{self, Target};
use crate::pages::open::view::{PageView, Subject};
use crate::pages::pack;
use crate::store::pages::PageFile;
use crate::thread::ThreadId;
use crate::thread::transcript::Content;
use crate::thread::transcript::page::Page;
use opened::{Open, OpenSite, What};
use seen::Seen;

const FILE: &str = "file:";

#[derive(Default)]
pub struct InWindow(Option<Open>);

fn joined(folder: &Path, named: &str) -> PathBuf {
    let is_address = named
        .get(..FILE.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(FILE));
    let local = is_address.then(|| pack::local(named)).flatten();
    let path = folder.join(local.unwrap_or_else(|| named.into()));
    std::path::absolute(&path).unwrap_or(path)
}

fn name_of(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

impl Desk {
    pub(in crate::desk) fn intend_large(&mut self, window: WindowName, intent: Intent) {
        match intent {
            Intent::OpenPage { thread, entry } if self.shows(window, thread) => {
                self.open_page(
                    window,
                    PageFile {
                        thread: ThreadId(thread),
                        entry,
                    },
                );
            }
            Intent::OpenFile { thread, path } if self.shows(window, thread) => {
                if let Some(folder) = self.folder_of(ThreadId(thread)) {
                    let path = joined(&folder, &path);
                    let title = name_of(&path);
                    let subject = Subject {
                        source: Some(path),
                        copy: None,
                    };
                    self.open_document(window, title, subject);
                }
            }
            Intent::CloseLarge { number } => {
                if self.large_mut(window, number).is_some() {
                    self.put_large(window, None);
                }
            }
            Intent::ReloadLarge { number } => self.reload_large(window, number),
            Intent::OpenSiteOutside { number } => {
                let url = self
                    .large_mut(window, number)
                    .and_then(|open| match &open.what {
                        What::Site(open) => Some(open.site.url().to_string()),
                        _ => None,
                    });
                if let Some(url) = url {
                    self.host.open_outside(url);
                }
            }
            _ => {}
        }
    }

    pub(in crate::desk) fn follow_link(&mut self, window: WindowName, url: &str) {
        match links::target(url) {
            Target::Site(site) if window == WindowName::Main => {
                let name = site.name();
                let open = OpenSite::new(site, self.shelf.clone());
                self.open_large(window, name, What::Site(open));
            }
            Target::Site(site) => self.host.open_outside(site.url().to_string()),
            Target::Outside(url) => self.host.open_outside(url),
            Target::Nothing => {}
        }
    }

    pub(in crate::desk) fn large_seen(&mut self, window: WindowName, number: u32, seen: Seen) {
        if let Some(open) = self.large_mut(window, number) {
            open.see(seen);
        }
    }

    pub(in crate::desk) fn close_large(&mut self, window: WindowName) {
        if let Some(window) = self.window_mut(window) {
            let open = window.large.0.as_ref();
            if open.is_some_and(|open| window.open.as_ref() != Some(&open.scope)) {
                window.large.0 = None;
            }
        }
    }

    pub(in crate::desk) fn large_of(&self, window: &Window) -> Option<Large> {
        window.large.0.as_ref().map(Open::large)
    }

    fn shows(&self, window: WindowName, thread: u64) -> bool {
        self.open_in(window) == Some(ThreadId(thread))
    }

    fn put_large(&mut self, window: WindowName, open: Option<Open>) {
        if let Some(window) = self.window_mut(window) {
            window.large.0 = open;
        }
    }

    fn large_mut(&mut self, window: WindowName, number: u32) -> Option<&mut Open> {
        let open = self.window_mut(window)?.large.0.as_mut();
        open.filter(|open| open.number == number)
    }

    fn open_page(&mut self, window: WindowName, file: PageFile) {
        let (page, copy) = self.page_of(file);
        if let Some(Page { title, source, .. }) = page.cloned() {
            let copy = Some(copy);
            self.open_document(window, title, Subject { source, copy });
        }
    }

    pub(in crate::desk) fn page_of(&self, file: PageFile) -> (Option<&Page>, PathBuf) {
        let talk = self.talks.get(&file.thread);
        let entry = talk.and_then(|talk| talk.entry_in(None, file.entry));
        let page = entry.and_then(|entry| match &entry.content {
            Content::Page(page) => Some(page),
            _ => None,
        });
        (page, file.path(self.store.folder()))
    }

    fn open_document(&mut self, window: WindowName, title: String, subject: Subject) {
        let page = PageView::new(subject, self.shelf.clone());
        self.open_large(window, title, What::Page(page));
    }

    fn open_large(&mut self, window: WindowName, title: String, what: What) {
        let scope = self.window(window).and_then(|window| window.open.clone());
        let Some(scope) = scope else {
            return;
        };
        let number = self.count();
        let mut open = Open {
            number,
            scope,
            title,
            what,
            round: 0,
        };
        self.look_at(window, &mut open);
        self.put_large(window, Some(open));
    }

    fn reload_large(&mut self, window: WindowName, number: u32) {
        let slot = self.window_mut(window).map(|window| &mut window.large.0);
        let open = slot.and_then(|slot| slot.take_if(|open| open.number == number));
        let Some(mut open) = open else {
            return;
        };
        open.begin_again();
        self.look_at(window, &mut open);
        self.put_large(window, Some(open));
    }
}
