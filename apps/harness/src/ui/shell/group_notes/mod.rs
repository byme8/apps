use gpui::{App, Context, Entity, Window, prelude::*};

use super::Shell;
use super::dialogs::{Purpose, Shown};
use crate::store::record::{GroupId, GroupRecord};
use crate::ui::close_dialog::Asked;
use crate::ui::group_notes::{NotesEditor, NotesEvent};

impl Shell {
    pub(super) fn open_notes(
        &mut self,
        group: GroupId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some() {
            return;
        }
        let Some(group) = self.with_present_writer(group) else {
            return;
        };
        let opener = window.focused(cx);
        let editor = cx.new(|cx| NotesEditor::new(group, window, cx));
        let events = cx.subscribe_in(&editor, window, Self::notes_event);
        self.show_dialog(Shown::Notes(editor), opener, events, cx);
    }

    fn with_present_writer(&self, group: GroupId) -> Option<GroupRecord> {
        let mut group = self.store.saved().group(group)?.clone();
        if let Some(by) = &mut group.notes_by {
            by.title = self.names.borrow().sender(by).to_string();
        }
        Some(group)
    }

    fn notes_event(
        &mut self,
        editor: &Entity<NotesEditor>,
        event: &NotesEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            NotesEvent::Edited => self.hold_quitting(cx),
            NotesEvent::Closed => {
                self.end_dialog(window, cx);
                self.hold_quitting(cx);
            }
            NotesEvent::Save => {
                let written = editor.read(cx).written();
                let changed = self.regroup(cx, |saved| {
                    saved.change_notes(written.group, &written.text, written.revision, None)
                });
                if changed.is_ok() {
                    self.end_dialog(window, cx);
                    self.hold_quitting(cx);
                }
            }
        }
    }

    pub(super) fn tell_notes_editor(&self, cx: &mut Context<Self>) {
        if let Some(editor) = self.notes_editor() {
            editor.update(cx, |editor, cx| {
                let group = self.with_present_writer(editor.group());
                editor.hear(group.as_ref(), cx);
            });
        }
    }

    pub(super) fn has_unsaved_notes(&self, cx: &App) -> bool {
        self.notes_editor()
            .is_some_and(|editor| editor.read(cx).has_unsaved())
    }

    pub(super) fn keeps_unsaved_notes(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.has_unsaved_notes(cx) {
            return false;
        }
        if let Some(editor) = self.notes_editor().cloned() {
            editor.update(cx, |editor, cx| editor.ask_to_leave(window, cx));
        }
        true
    }

    pub(super) fn ask_to_delete_group(
        &mut self,
        group: GroupId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let saved = self.store.saved();
        let Some(record) = saved.group(group) else {
            return;
        };
        if record.notes.is_empty() {
            self.delete_group(group, window, cx);
            return;
        }
        let asked = Asked::DeleteGroup {
            name: record.name.clone(),
            threads: saved.listed_in(group),
        };
        self.ask(Purpose::DeleteGroup(group), asked, window, cx);
    }

    pub(super) fn delete_group(
        &mut self,
        group: GroupId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.regroup(cx, |saved| saved.delete_group(group));
        self.leave_empty_sidebar(window, cx);
    }
}
