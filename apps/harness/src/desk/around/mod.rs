pub mod carrying;
mod citing;
mod details;
pub mod forking;
mod repository;
pub(in crate::desk) mod sub_agent;
pub mod switching;

use std::path::PathBuf;

use crate::desk::windows::Window;
use crate::desk::{Desk, WindowName};
use crate::link::intent::Intent;
use crate::link::outlet::around;
use crate::link::shown::cited;
use crate::thread::ThreadId;
use details::Shown;
#[cfg(test)]
pub(in crate::desk) use details::home_shortened;
use repository::Repositories;

#[derive(Default)]
pub struct Around {
    repositories: Repositories,
}

#[derive(Default)]
pub struct InWindow {
    watches: bool,
    shown: Option<Shown>,
}

impl Desk {
    pub(in crate::desk) fn intend_around(&mut self, window: WindowName, intent: Intent) {
        match intent {
            Intent::Show { scope } => self.show_scope(window, scope),
            Intent::SidePanel { thread, act } => self.act_in_side_panel(ThreadId(thread), act),
            Intent::SidePanelWidth { width } => {
                self.store
                    .change(|saved| saved.side_panel_width = Some(width));
            }
            Intent::KeepDetails { is_shown } => {
                self.store.change(|saved| saved.hides_details = !is_shown);
            }
            Intent::WatchDetails { is_seen } => self.watch_details(window, is_seen),
            Intent::OpenFolder { thread } => {
                if let Some(folder) = self.folder_of(ThreadId(thread)) {
                    self.host.open_folder(folder);
                }
            }
            Intent::OpenChanges { thread } => self.open_changes(ThreadId(thread)),
            Intent::StopWork { thread, work } => self.stop_work(ThreadId(thread), &work),
            Intent::Board(at) => self.act_on_board(window, at.act),
            Intent::Cite(citing) => self.cite(citing),
            Intent::Fork(citing) => self.fork(window, citing),
            Intent::Comment {
                thread,
                citation,
                text,
            } => self.with_thread(ThreadId(thread), |talk| talk.comment(citation, &text)),
            Intent::Uncite { thread, citation } => {
                self.with_thread(ThreadId(thread), |talk| talk.uncite(citation));
            }
            _ => {}
        }
    }

    pub(in crate::desk) fn folder_of(&self, thread: ThreadId) -> Option<PathBuf> {
        let record = self.store.thread(thread)?;
        Some(record.folder.clone())
    }

    pub(in crate::desk) fn show_details(&mut self) {
        self.follow_scopes();
        self.follow_repositories();
        self.follow_details();
    }

    pub(in crate::desk) fn around_of(&self, window: &Window) -> around::Around {
        let talk = window.thread().and_then(|thread| self.talks.get(&thread));
        let shown = window.around.shown.as_ref();
        let citations = talk.map_or(&[][..], |talk| talk.draft.cited.citations());
        let citations = citations.iter();
        let (side_panel, side_text) = self.side_panel_of(window);
        around::Around {
            side_panel,
            side_text,
            side_panel_width: self.store.saved().side_panel_width,
            is_hidden: self.store.saved().hides_details,
            details: shown.map(|shown| shown.details.clone()),
            foot: talk.and_then(|talk| sub_agent::foot(talk, window)),
            citations: citations
                .map(|drafted| cited::citation(drafted.id, &drafted.citation))
                .collect(),
        }
    }
}
