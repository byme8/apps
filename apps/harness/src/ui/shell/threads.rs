use std::path::Path;

use gpui::{Context, Entity, Window, prelude::*};

use super::Shell;
use crate::harness::{Harness, HarnessState};
use crate::server::ServerState;
use crate::store::images;
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::thread::state::{Problem, State};
use crate::ui::pane::{Pane, PaneStart};
use crate::ui::tabs::Tabs;

const TO_BE_CHOSEN: &str = "";

impl Shell {
    pub(super) fn change_tabs(&self, cx: &mut Context<Self>, change: impl FnOnce(&mut Tabs)) {
        self.bar.update(cx, |bar, cx| bar.change(cx, change));
    }

    pub(super) fn restore(&mut self, folder: Option<&Path>, cx: &mut Context<Self>) {
        let Some(folder) = folder else {
            self.change_tabs(cx, |_| {});
            return;
        };
        let last = self.store.saved().last_harness.clone();
        let draft = self.store.new_thread(cx, TO_BE_CHOSEN, folder);
        self.store.change(cx, |saved| saved.last_harness = last);
        self.change_tabs(cx, |tabs| {
            if let Some(last) = tabs.list().len().checked_sub(1) {
                tabs.activate(last);
            }
            tabs.open(draft, false, |_| false);
        });
    }

    pub(super) fn add_draft(
        &mut self,
        harness: &str,
        folder: &Path,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let draft = self.store.new_thread(cx, harness, folder);
        self.change_tabs(cx, |tabs| tabs.open(draft, false, |_| false));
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
        self.store.change(cx, |saved| {
            for record in saved.threads.iter_mut().filter(|record| undecided(record)) {
                record.harness.clone_from(&chosen);
            }
            saved.last_harness = Some(chosen);
        });
    }

    pub(super) fn is_unknown(&self, record: &Record) -> bool {
        let is_its = |harness: &Harness| harness.id == record.harness;
        !self.harnesses.is_empty() && !self.harnesses.iter().any(is_its)
    }

    pub(super) fn show_in_tab(&self, thread: ThreadId, preview: bool, cx: &mut Context<Self>) {
        let store = &self.store;
        self.change_tabs(cx, |tabs| {
            tabs.open(thread, preview, |shown| {
                store.thread(shown).is_none_or(|record| record.started)
            });
        });
    }

    pub(super) fn open_thread(
        &mut self,
        thread: ThreadId,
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
            options: record.options.clone(),
            conversations: self.store.conversations().clone(),
            unsent: record.unsent.clone(),
            images: images::folder_in(self.store.folder()),
            has_console: self.has_console,
        };
        let pane = cx.new(|cx| Pane::new(start, window, cx));
        cx.subscribe_in(&pane, window, move |shell, _, event, window, cx| {
            shell.heard(thread, event, window, cx);
        })
        .detach();
        self.panes.insert(thread, pane.clone());
        if self.server == ServerState::Running {
            self.equip(&pane, cx);
        }
    }

    pub(super) fn open_anew_when_gone(&self, thread: ThreadId, cx: &mut Context<Self>) {
        let (Some(pane), Some(record)) = (self.panes.get(&thread), self.store.thread(thread))
        else {
            return;
        };
        let is_gone = matches!(
            pane.read(cx).thread().state(),
            State::Failed(Problem::Gone(_))
        );
        if is_gone && !record.settled {
            pane.update(cx, |pane, cx| pane.open_anew(cx));
        }
    }

    pub(super) fn drop_closed(&mut self, cx: &mut Context<Self>) {
        if !self.store.is_saving() {
            return;
        }
        let tabs = self.bar.read(cx).tabs();
        let is_done = |thread: ThreadId, pane: &Entity<Pane>| {
            let shown = pane.read(cx).thread();
            let is_closed = *shown.state() == State::Closed && !shown.is_closing();
            tabs.find(thread).is_none() && is_closed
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

    pub(super) fn remove(&mut self, thread: ThreadId, cx: &mut Context<Self>) {
        self.save_unsent_of(thread, cx);
        if let Some(pane) = self.panes.remove(&thread) {
            pane.update(cx, |pane, cx| {
                pane.save(cx);
                pane.stop(cx);
                pane.close(cx);
            });
        }
        self.unsaved.remove(&thread);
        self.store.remove(cx, thread);
        self.change_tabs(cx, |tabs| tabs.remove(&[thread]));
    }
}
