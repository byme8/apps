mod drafts;
mod folders;
mod from_app;
mod second_start;

use std::path::PathBuf;

use super::{Desk, Note, WindowName, aside};
use crate::link::around::together::Place;
use crate::server::ServerState;
use crate::store::list_without_store;
use crate::store::record::Saved;
use crate::thread::ThreadId;

const DEV_PROMPT: &str = "HARNESS_DEV_PROMPT";

pub struct StartAt {
    pub folder: PathBuf,
    pub place: Place,
}

impl StartAt {
    pub fn in_folder(folder: PathBuf) -> Self {
        Self {
            folder,
            place: Place::Folder,
        }
    }
}

pub struct Start {
    folder: Option<PathBuf>,
    thread: Option<ThreadId>,
    pub prompt: Option<String>,
    has_looked_for_due: bool,
}

impl Start {
    pub fn new(folder: Option<PathBuf>, thread: Option<ThreadId>) -> Self {
        Self {
            folder,
            thread,
            prompt: std::env::var(DEV_PROMPT).ok(),
            has_looked_for_due: false,
        }
    }
}

impl Desk {
    pub(super) fn follow_store(&mut self) {
        let (listed, inbox) = (self.store.listed(), self.inbox.clone());
        aside("harness-list", move || {
            let saved = listed.recv();
            let saved = saved.unwrap_or_else(|_| list_without_store());
            let _ = inbox.send(Note::Listed(saved));
        });
        let (troubles, inbox) = (self.store.troubles(), self.inbox.clone());
        aside("harness-troubles", move || {
            for () in troubles {
                if inbox.send(Note::Troubled).is_err() {
                    return;
                }
            }
        });
        self.troubled();
        if let Some(starts) = self.store.requests() {
            let inbox = self.inbox.clone();
            aside("harness-starts", move || {
                for asked in starts {
                    if inbox.send(Note::Started(asked)).is_err() {
                        return;
                    }
                }
            });
        }
    }

    pub(super) fn listed(&mut self, saved: Saved) {
        if self.leaving.is_some() {
            return;
        }
        let before = saved.open;
        self.store.take(saved);
        self.renew_main();
        let main = WindowName::Main;
        let visited = before.filter(|id| self.store.saved().apparatus.main != Some(*id));
        if let Some(window) = self.window_mut(main) {
            window.visited.extend(visited);
        }
        let folder = self.start.folder.take();
        let draft = folder.map(|folder| self.new_draft_to_choose(&folder));
        self.choose_harnesses();
        self.tell_names();
        self.open_sharing();
        let wanted = self.start.thread.take();
        let wanted = wanted.filter(|id| self.store.thread(*id).is_some());
        if let Some(thread) = draft.or(wanted) {
            self.open(main, thread);
        } else if let Some(thread) = before {
            self.open_as_folded(main, thread);
        }
        for asked in std::mem::take(&mut self.asked) {
            self.started(asked);
        }
        self.start_what_is_due();
        if self.is_about_to_quit() {
            self.quit_when_typed();
        }
    }

    pub(super) fn start_what_is_due(&mut self) {
        let is_ready = self.store.is_listed() && self.server == ServerState::Running;
        if !is_ready || self.start.has_looked_for_due {
            return;
        }
        self.start.has_looked_for_due = true;
        for thread in self.due_tasks() {
            self.start_waiting(thread);
        }
    }
}
