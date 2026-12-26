use std::path::Path;

use gpui::{Context, Entity, Window, prelude::*};

use super::Shell;
use crate::harness::{Harness, HarnessState};
use crate::server::ServerState;
use crate::store::images;
use crate::store::record::Record;
use crate::store::tree::Place;
use crate::thread::ThreadId;
use crate::thread::state::State;
use crate::ui::pane::{Opener, Pane, PaneStart};

pub(super) const TO_BE_CHOSEN: &str = "";

impl Shell {
    fn new_draft(
        &mut self,
        harness: &str,
        folder: &Path,
        place: Place,
        cx: &mut Context<Self>,
    ) -> ThreadId {
        let last = self.store.saved().last_harness.clone();
        let draft = self.store.new_thread(cx, harness, folder);
        self.store.change(cx, |saved| {
            if harness == TO_BE_CHOSEN {
                saved.last_harness = last;
            }
            let _ = saved.place(draft, place);
        });
        self.show_section_of(draft, cx);
        draft
    }

    pub(super) fn restore(
        &mut self,
        folder: Option<&Path>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.visited.is_empty() {
            self.visited.extend(self.store.saved().open);
        }
        let draft = folder.map(|folder| self.new_draft(TO_BE_CHOSEN, folder, Place::Folder, cx));
        self.choose_harnesses(cx);
        self.equip_all(cx);
        match draft.or(self.store.saved().open) {
            Some(thread) => self.open_as_folded(thread, window, cx),
            None => self.refresh(cx),
        }
        self.close_threads(window, cx);
    }

    pub(super) fn add_draft(
        &mut self,
        harness: &str,
        folder: &Path,
        place: Place,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let draft = self.new_draft(harness, folder, place, cx);
        self.open(draft, window, cx);
        self.focus_message_soon(window, cx);
    }

    pub(super) fn choose_harnesses(&mut self, cx: &mut Context<Self>) {
        let undecided = |record: &Record| record.harness == TO_BE_CHOSEN;
        if !self.store.saved().threads.iter().any(undecided) {
            return;
        }
        let last = self.store.saved().last_harness.as_ref();
        let is_ready = |state: &HarnessState| matches!(state, HarnessState::Ready { .. });
        let mut offered = self.harnesses.iter();
        let chosen = offered
            .clone()
            .find(|harness| Some(&harness.id) == last)
            .or_else(|| offered.find(|harness| is_ready(&harness.state)))
            .or(self.harnesses.first());
        let Some(chosen) = chosen.map(|harness| harness.id.clone()) else {
            return;
        };
        let decided = self.store.change(cx, |saved| {
            let default = saved.default_modes.get(&chosen).map(String::as_str);
            let mut decided = Vec::new();
            for record in saved.threads.iter_mut().filter(|record| undecided(record)) {
                record.harness.clone_from(&chosen);
                record.begin_in(default);
                decided.push((record.id, record.picked()));
            }
            saved.last_harness = Some(chosen);
            decided
        });
        for (thread, picked) in decided {
            if let Some(pane) = self.panes.get(&thread) {
                pane.update(cx, |pane, _| pane.want(picked));
            }
        }
    }

    pub(super) fn is_unknown(&self, record: &Record) -> bool {
        let is_its = |harness: &Harness| harness.id == record.harness;
        !self.harnesses.is_empty() && !self.harnesses.iter().any(is_its)
    }

    pub(super) fn open_thread(
        &mut self,
        thread: ThreadId,
        opener: Opener,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.panes.contains_key(&thread) {
            return;
        }
        let Some(record) = self.store.thread(thread) else {
            return;
        };
        let start = PaneStart {
            id: thread,
            harness: record.harness.clone(),
            folder: record.folder.clone(),
            options: record.picked(),
            conversations: self.store.conversations().clone(),
            unsent: record.unsent.clone(),
            halted: record.halted,
            notes_seen: record.notes_seen,
            group: self.store.saved().group_of(thread).cloned(),
            images: images::folder_in(self.store.folder()),
            has_console: self.has_console,
            opener,
            names: self.names.borrow().clone(),
        };
        let is_draft = !record.started;
        let pane = cx.new(|cx| Pane::new(start, window, cx));
        if is_draft {
            pane.update(cx, |pane, _| pane.mark_draft());
        }
        cx.subscribe_in(&pane, window, move |shell, _, event, window, cx| {
            shell.heard(thread, event, window, cx);
        })
        .detach();
        self.panes.insert(thread, pane.clone());
        if self.server == ServerState::Running {
            self.equip(&pane, cx);
        }
    }

    pub(super) fn drop_closed(&mut self, cx: &mut Context<Self>) {
        if !self.store.is_saving() {
            return;
        }
        let is_done = |thread: ThreadId, pane: &Entity<Pane>| {
            let pane = pane.read(cx);
            let shown = pane.thread();
            let is_closed = *shown.state() == State::Closed && !shown.is_closing();
            let is_needed = pane.has_to_deliver() || pane.is_adding();
            is_closed && !is_needed && !self.visited.contains(&thread)
        };
        let done: Vec<ThreadId> = self
            .panes
            .iter()
            .filter(|(thread, pane)| is_done(**thread, pane))
            .map(|(thread, _)| *thread)
            .collect();
        for thread in done {
            self.save_unsent_of(thread, cx);
            self.save_conversation(thread, cx);
            self.panes.remove(&thread);
        }
    }
}
