mod theirs;
mod view;

use std::time::Instant;

use gpui::{
    App, Context, Entity, EventEmitter, Focusable, KeyBinding, ScrollHandle, Subscription, Window,
    actions, prelude::*,
};
use ui_kit_gpui::dialog_focus::DialogFocus;
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};

use crate::store::groups::{NOTES_LIMIT, cleaned};
use crate::store::record::{GroupId, GroupRecord};
use theirs::Theirs;

actions!(harness_group_notes, [SaveNotes]);

const KEY_CONTEXT: &str = "HarnessGroupNotes";
const PLACEHOLDER: &str = "What should every agent in this group know?";
const ROW: f32 = 20.0;
const AROUND_FIELD: f32 = 330.0;
const FEWEST_ROWS: usize = 3;
const FEW_ROWS: usize = 10;
const MOST_ROWS: usize = 18;

pub fn bind_keys(cx: &mut App) {
    let key = if cfg!(target_os = "macos") {
        "cmd-enter"
    } else {
        "ctrl-enter"
    };
    cx.bind_keys([KeyBinding::new(key, SaveNotes, Some(KEY_CONTEXT))]);
}

pub enum NotesEvent {
    Edited,
    Save,
    Closed,
}

pub struct Written {
    pub group: GroupId,
    pub text: String,
    pub revision: u64,
}

pub struct NotesEditor {
    present: GroupRecord,
    is_gone: bool,
    rests_on: String,
    revision: u64,
    typed: String,
    length: usize,
    field: Entity<TextField>,
    theirs: Option<Theirs>,
    is_leaving: bool,
    focus: DialogFocus,
    scroll: ScrollHandle,
    born: Instant,
    opened: Option<f64>,
    _field_events: Subscription,
}

impl EventEmitter<NotesEvent> for NotesEditor {}

fn rows(window: &Window) -> (usize, usize) {
    let height = f32::from(window.viewport_size().height);
    let fitting = ((height - AROUND_FIELD) / ROW).max(0.0) as usize;
    let most = fitting.clamp(FEWEST_ROWS, MOST_ROWS);
    (most.min(FEW_ROWS), most)
}

impl NotesEditor {
    pub fn new(group: GroupRecord, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (fewest, most) = rows(window);
        let text = group.notes.clone();
        let field = cx.new(|cx| {
            TextField::new(cx)
                .with_label("Notes")
                .with_placeholder(PLACEHOLDER)
                .with_text(text)
                .multiline(fewest, most)
        });
        let events = cx.subscribe_in(&field, window, Self::field_event);
        let mut focus = DialogFocus::new(cx);
        focus.open(Some(&field.focus_handle(cx)), window, cx);
        Self {
            is_gone: false,
            rests_on: group.notes.clone(),
            revision: group.revision,
            typed: group.notes.clone(),
            length: group.notes.chars().count(),
            present: group,
            field,
            theirs: None,
            is_leaving: false,
            focus,
            scroll: ScrollHandle::new(),
            born: Instant::now(),
            opened: None,
            _field_events: events,
        }
    }

    pub fn group(&self) -> GroupId {
        self.present.id
    }

    pub fn has_unsaved(&self) -> bool {
        self.typed != self.rests_on
    }

    pub fn written(&self) -> Written {
        Written {
            group: self.present.id,
            text: self.typed.clone(),
            revision: self.revision,
        }
    }

    pub fn hear(&mut self, group: Option<&GroupRecord>, cx: &mut Context<Self>) {
        let Some(group) = group else {
            self.is_gone = true;
            cx.notify();
            return;
        };
        if self.present == *group {
            return;
        }
        let has_new_notes = self.present.revision != group.revision;
        self.present.clone_from(group);
        if has_new_notes {
            if !self.has_unsaved() {
                self.use_theirs(cx);
            } else if self.typed == group.notes {
                self.rest_on_present();
            } else {
                self.theirs = Some(Theirs::of(group, cx));
            }
        }
        cx.notify();
    }

    fn rest_on_present(&mut self) {
        self.rests_on.clone_from(&self.present.notes);
        self.revision = self.present.revision;
        self.theirs = None;
        self.is_leaving &= self.has_unsaved();
    }

    fn take_typed(&mut self, text: &str) {
        self.typed = cleaned(text);
        self.length = self.typed.chars().count();
    }

    fn use_theirs(&mut self, cx: &mut Context<Self>) {
        let text = self.present.notes.clone();
        self.take_typed(&text);
        self.field.update(cx, |field, cx| field.set_text(text, cx));
        self.rest_on_present();
        cx.emit(NotesEvent::Edited);
        cx.notify();
    }

    fn keep_mine(&mut self, cx: &mut Context<Self>) {
        self.rest_on_present();
        cx.emit(NotesEvent::Edited);
        cx.notify();
    }

    fn can_save(&self) -> bool {
        let is_short = self.length <= NOTES_LIMIT;
        is_short && self.theirs.is_none() && !self.is_gone && self.has_unsaved()
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        if self.can_save() {
            cx.emit(NotesEvent::Save);
        }
    }

    fn field_event(
        &mut self,
        field: &Entity<TextField>,
        event: &TextFieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TextFieldEvent::Changed => {
                let text = field.read(cx).text().to_string();
                self.take_typed(&text);
                self.is_leaving = false;
                if self.theirs.is_some() && self.typed == self.present.notes {
                    self.rest_on_present();
                }
                cx.emit(NotesEvent::Edited);
                cx.notify();
            }
            TextFieldEvent::Cancel => self.cancel(window, cx),
            TextFieldEvent::Submit => {}
        }
    }

    pub fn ask_to_leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_leaving = true;
        window.focus(self.focus.initial(), cx);
        cx.notify();
    }

    fn keep_editing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_leaving = false;
        self.focus_field(window, cx);
        cx.notify();
    }

    fn focus_field(&self, window: &mut Window, cx: &mut Context<Self>) {
        let field = self.field.focus_handle(cx);
        window.focus(&field, cx);
    }

    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_leaving {
            self.keep_editing(window, cx);
        } else if self.has_unsaved() {
            self.ask_to_leave(window, cx);
        } else {
            cx.emit(NotesEvent::Closed);
        }
    }
}
