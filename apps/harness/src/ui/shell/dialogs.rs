use gpui::{
    AnyElement, Bounds, Context, Entity, FocusHandle, Pixels, Subscription, Window, prelude::*,
};

use super::Shell;
use super::starting::Target;
use crate::thread::ThreadId;
use crate::ui::close_dialog::{Asked, CloseDialog, CloseDialogEvent};
use crate::ui::new_thread::FolderPicker;

pub enum Purpose {
    Quit,
    Remove(ThreadId),
    CloseDraft {
        draft: ThreadId,
        rest: Vec<ThreadId>,
    },
}

enum Shown {
    Folders(Entity<FolderPicker>),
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
            Shown::Folders(picker) => picker.clone().into_any_element(),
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

    pub(super) fn pick_folder(
        &mut self,
        target: Target,
        near: Option<Bounds<Pixels>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some() || !self.store.is_listed() {
            return;
        }
        let opener = window.focused(cx);
        let offered = self.offered_folders(target);
        let picker = cx.new(|cx| FolderPicker::new(offered, near, window, cx));
        let events = cx.subscribe_in(&picker, window, move |shell, _, event, window, cx| {
            shell.end_dialog(window, cx);
            shell.folder_event(target, event, window, cx);
        });
        self.dialog = Some(Dialog {
            shown: Shown::Folders(picker),
            opener,
            _events: events,
        });
        cx.notify();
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
