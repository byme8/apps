use gpui::{
    AnyElement, Bounds, Context, Entity, FocusHandle, Pixels, Subscription, Window, prelude::*,
};

use super::Shell;
use super::starting::Target;
use crate::store::record::GroupId;
use crate::store::tree::Place;
use crate::thread::ThreadId;
use crate::ui::close_dialog::{Asked, CloseDialog, CloseDialogEvent};
use crate::ui::group_notes::NotesEditor;
use crate::ui::new_thread::FolderPicker;
use crate::ui::parent_picker::{ParentEvent, ParentPicker};

pub enum Purpose {
    Quit,
    Remove(ThreadId),
    RemoveTree {
        thread: ThreadId,
        below: Vec<ThreadId>,
    },
    SettleTree {
        thread: ThreadId,
        below: Vec<ThreadId>,
    },
    DiscardDraft(ThreadId),
    DeleteGroup(GroupId),
}

pub(super) enum Shown {
    Notes(Entity<NotesEditor>),
    Folders(Entity<FolderPicker>),
    Parents(Entity<ParentPicker>),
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
            Shown::Notes(editor) => editor.clone().into_any_element(),
            Shown::Folders(picker) => picker.clone().into_any_element(),
            Shown::Parents(picker) => picker.clone().into_any_element(),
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

    pub(super) fn notes_editor(&self) -> Option<&Entity<NotesEditor>> {
        match &self.dialog.as_ref()?.shown {
            Shown::Notes(editor) => Some(editor),
            Shown::Folders(_) | Shown::Parents(_) | Shown::Close(..) => None,
        }
    }

    pub(super) fn show_dialog(
        &mut self,
        shown: Shown,
        opener: Option<FocusHandle>,
        events: Subscription,
        cx: &mut Context<Self>,
    ) {
        self.dialog = Some(Dialog {
            shown,
            opener,
            _events: events,
        });
        cx.notify();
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
        self.show_dialog(Shown::Folders(picker), opener, events, cx);
    }

    pub(super) fn pick_parent(
        &mut self,
        thread: ThreadId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some() {
            return;
        }
        let opener = window.focused(cx);
        let offered = self.sidebar.read(cx).parents_for(thread);
        let picker = cx.new(|cx| ParentPicker::new(&offered, window, cx));
        let events = cx.subscribe_in(&picker, window, move |shell, _, event, window, cx| {
            shell.end_dialog(window, cx);
            if let ParentEvent::Picked(parent) = event {
                shell
                    .sidebar
                    .update(cx, |sidebar, _| sidebar.follow_cursor());
                shell.place(thread, Place::Under(*parent), cx);
            }
        });
        self.show_dialog(Shown::Parents(picker), opener, events, cx);
    }

    pub(super) fn end_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Shown> {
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
        self.show_dialog(Shown::Close(dialog, purpose), opener, events, cx);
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
            Purpose::DeleteGroup(group) => self.delete_group(group, window, cx),
            Purpose::Remove(thread) | Purpose::DiscardDraft(thread) => {
                self.remove(&[thread], window, cx);
            }
            Purpose::RemoveTree { thread, below } => match event {
                CloseDialogEvent::OnlyThis => self.remove(&[thread], window, cx),
                _ => self.remove_tree(thread, &below, window, cx),
            },
            Purpose::SettleTree { thread, below } => match event {
                CloseDialogEvent::OnlyThis => self.settle(&[thread], window, cx),
                _ => self.settle_tree(thread, &below, window, cx),
            },
        }
    }
}
