use std::cmp::Reverse;
use std::path::PathBuf;

use gpui::{AnyElement, Context, Entity, FocusHandle, Subscription, Window, prelude::*};

use super::Shell;
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::ui::close_dialog::{Asked, CloseDialog, CloseDialogEvent};
use crate::ui::new_thread::{NewThread, NewThreadEvent};

pub enum Purpose {
    Quit,
    Remove(ThreadId),
    CloseDraft {
        draft: ThreadId,
        rest: Vec<ThreadId>,
    },
}

enum Shown {
    NewThread(Entity<NewThread>),
    Close(Entity<CloseDialog>, Purpose),
}

pub struct Dialog {
    shown: Shown,
    opener: Option<FocusHandle>,
    _events: Subscription,
}

impl Dialog {
    pub fn element(&self) -> AnyElement {
        match &self.shown {
            Shown::NewThread(dialog) => dialog.clone().into_any_element(),
            Shown::Close(dialog, _) => dialog.clone().into_any_element(),
        }
    }
}

impl Shell {
    pub(super) fn is_asking_to_quit(&self) -> bool {
        self.dialog
            .as_ref()
            .is_some_and(|dialog| matches!(dialog.shown, Shown::Close(_, Purpose::Quit)))
    }

    pub(super) fn ask_for_thread(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() || !self.store.is_listed() {
            return;
        }
        let opener = window.focused(cx);
        let dialog = cx.new(|cx| NewThread::new(window, cx));
        let events = cx.subscribe_in(&dialog, window, Self::new_thread_event);
        self.dialog = Some(Dialog {
            shown: Shown::NewThread(dialog),
            opener,
            _events: events,
        });
        self.fill_new_thread(cx);
        cx.notify();
    }

    fn recent_folders(&self) -> Vec<PathBuf> {
        let mut records: Vec<&Record> = self.store.saved().threads.iter().collect();
        records.sort_by_key(|record| Reverse((record.used, record.id.0)));
        let mut folders: Vec<PathBuf> = Vec::new();
        for record in records {
            if !folders.contains(&record.folder) {
                folders.push(record.folder.clone());
            }
        }
        folders
    }

    pub(super) fn fill_new_thread(&self, cx: &mut Context<Self>) {
        let Some(Dialog {
            shown: Shown::NewThread(dialog),
            ..
        }) = &self.dialog
        else {
            return;
        };
        let recent = self.recent_folders();
        let harnesses = self.harnesses.clone();
        let last = self.store.saved().last_harness.clone();
        dialog.update(cx, |dialog, cx| dialog.show(recent, harnesses, last, cx));
    }

    fn new_thread_event(
        &mut self,
        _: &Entity<NewThread>,
        event: &NewThreadEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.end_dialog(window, cx);
        match event {
            NewThreadEvent::Start { harness, folder } => {
                self.add_draft(harness, folder, window, cx);
            }
            NewThreadEvent::OpenSettings => self.open_settings(cx),
            NewThreadEvent::Cancelled => {}
        }
    }

    fn end_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Shown> {
        let dialog = self.dialog.take()?;
        match dialog.opener.filter(|opener| opener.is_rendered(window)) {
            Some(opener) => window.focus(&opener, cx),
            None => self.focus_message(window, cx),
        }
        cx.notify();
        Some(dialog.shown)
    }

    pub(super) fn ask(
        &mut self,
        purpose: Purpose,
        asked: Asked,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_asking_to_quit() {
            self.quit_requests.refuse(cx);
        }
        let opener = match self.dialog.take() {
            Some(replaced) => replaced.opener,
            None => window.focused(cx),
        };
        let dialog = cx.new(|cx| CloseDialog::new(asked, window, cx));
        let events = cx.subscribe_in(&dialog, window, Self::close_dialog_event);
        self.dialog = Some(Dialog {
            shown: Shown::Close(dialog, purpose),
            opener,
            _events: events,
        });
        cx.notify();
    }

    fn close_dialog_event(
        &mut self,
        _: &Entity<CloseDialog>,
        event: &CloseDialogEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(Shown::Close(_, purpose)) = self.end_dialog(window, cx) else {
            return;
        };
        if matches!(event, CloseDialogEvent::Cancelled) {
            if matches!(purpose, Purpose::Quit) {
                self.quit_requests.refuse(cx);
            }
            return;
        }
        match purpose {
            Purpose::Quit => self.stop_and_quit(cx),
            Purpose::Remove(thread) => self.remove(thread, cx),
            Purpose::CloseDraft { draft, rest } => {
                self.remove(draft, cx);
                self.ask_about_drafts(rest, window, cx);
            }
        }
    }

    pub(super) fn ask_to_remove(
        &mut self,
        thread: ThreadId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(named) = self.named(thread) else {
            return;
        };
        let pane = self.panes.get(&thread);
        let working = pane.is_some_and(|pane| pane.read(cx).thread().is_busy());
        let unsent = self.holds_text(thread, cx);
        if !working && !unsent {
            self.remove(thread, cx);
            return;
        }
        let asked = Asked::Remove {
            thread: named,
            working,
            unsent,
        };
        self.ask(Purpose::Remove(thread), asked, window, cx);
    }

    pub(super) fn ask_about_drafts(
        &mut self,
        mut drafts: Vec<ThreadId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if drafts.is_empty() {
            return;
        }
        let draft = drafts.remove(0);
        self.change_tabs(cx, |tabs| {
            if let Some(at) = tabs.find(draft) {
                tabs.activate(at);
            }
        });
        let purpose = Purpose::CloseDraft {
            draft,
            rest: drafts,
        };
        self.ask(purpose, Asked::CloseDraft, window, cx);
    }
}
