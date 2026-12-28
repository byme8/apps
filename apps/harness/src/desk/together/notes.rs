use super::Question;
use super::notes_editor::{After, NotesEditor};
use crate::desk::asking::{Asking, DialogKind};
use crate::desk::{Desk, WindowName};
use crate::link::around::together::{NotesDialog, NotesStep};
use crate::link::threads::Dialog;
use crate::store::record::{GroupId, GroupRecord};

fn editor_in(asking: &mut Asking) -> Option<&mut NotesEditor> {
    match &mut asking.what {
        DialogKind::Together(Question::Notes(editor)) => Some(editor),
        _ => None,
    }
}

impl Desk {
    fn with_present_writer(&self, group: GroupId) -> Option<GroupRecord> {
        let mut group = self.store.saved().group(group)?.clone();
        if let Some(by) = &mut group.notes_by {
            by.title = self.names.sender(by).to_string();
        }
        Some(group)
    }

    pub(super) fn open_notes(&mut self, name: WindowName, group: GroupId) {
        self.tell_names();
        let Some(group) = self.with_present_writer(group) else {
            return;
        };
        let editor = Box::new(NotesEditor::new(group));
        let shown = editor.dialog(0);
        self.ask(
            name,
            DialogKind::Together(Question::Notes(editor)),
            |number| Dialog::Notes(Box::new(NotesDialog { number, ..shown })),
        );
    }

    fn edit_notes<R>(
        &mut self,
        name: WindowName,
        edit: impl FnOnce(&mut NotesEditor) -> R,
    ) -> Option<R> {
        let asking = self.window_mut(name)?.dialog.as_mut()?;
        let number = asking.number;
        let editor = editor_in(asking)?;
        let result = edit(editor);
        let dialog = editor.dialog(number);
        asking.dialog = Dialog::Notes(Box::new(dialog));
        Some(result)
    }

    fn hear_notes(&mut self, name: WindowName) -> bool {
        let asking = self.window_mut(name).and_then(|w| w.dialog.as_mut());
        let Some(editor) = asking.and_then(editor_in) else {
            return false;
        };
        let group = editor.group();
        let present = self.with_present_writer(group);
        let has_new = self.edit_notes(name, |editor| editor.hear(present.as_ref()));
        has_new == Some(true)
    }

    pub(super) fn tell_notes_editors(&mut self) {
        let names: Vec<WindowName> = self.windows.iter().map(|window| window.name).collect();
        for name in names {
            self.hear_notes(name);
        }
    }

    pub(super) fn take_notes_step(&mut self, name: WindowName, number: u32, step: NotesStep) {
        let asking = self.window(name).and_then(|window| window.dialog.as_ref());
        if asking.is_none_or(|asking| asking.number != number) {
            return;
        }
        let has_new = self.hear_notes(name);
        if has_new && matches!(step, NotesStep::KeepMine) {
            return;
        }
        match self.edit_notes(name, |editor| editor.take(step)) {
            Some(After::Closes) => self.close_notes(name),
            Some(After::Saves) => self.save_notes(name),
            Some(After::Stays) | None => {}
        }
    }

    fn save_notes(&mut self, name: WindowName) {
        let Some(written) = self.edit_notes(name, |editor| editor.written()) else {
            return;
        };
        let changed = self.regroup(|saved| {
            saved.change_notes(written.group, &written.text, written.revision, None)
        });
        if changed.is_ok() {
            self.close_notes(name);
        } else {
            self.hear_notes(name);
        }
    }

    fn close_notes(&mut self, name: WindowName) {
        if let Some(window) = self.window_mut(name) {
            window.dialog = None;
        }
    }

    pub(in crate::desk) fn asks_about_notes(&mut self) -> bool {
        let names: Vec<WindowName> = self.windows.iter().map(|window| window.name).collect();
        let mut asks = false;
        for name in names {
            asks |= self.edit_notes(name, NotesEditor::keeps_unsaved) == Some(true);
        }
        asks
    }
}
