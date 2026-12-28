use crate::link::around::together::{NotesDialog, NotesStep, Theirs};
use crate::store::groups::{NOTES_LIMIT, cleaned};
use crate::store::record::{GroupId, GroupRecord};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    Stays,
    Saves,
    Closes,
}

pub struct Written {
    pub group: GroupId,
    pub text: String,
    pub revision: u64,
}

struct Earlier {
    put: u32,
    text: String,
}

pub struct NotesEditor {
    present: GroupRecord,
    is_gone: bool,
    rests_on: String,
    revision: u64,
    typed: String,
    length: usize,
    put: u32,
    earlier: Option<Earlier>,
    theirs: Option<Theirs>,
    is_leaving: bool,
}

fn theirs(group: &GroupRecord) -> Theirs {
    let by = group.notes_by.as_ref();
    let by = by.map_or_else(
        || "The user".to_string(),
        |by| format!("\u{201C}{}\u{201D}", by.title),
    );
    let line = if group.notes.is_empty() {
        format!("{by} removed these notes while you were writing.")
    } else {
        format!("{by} changed these notes while you were writing:")
    };
    Theirs {
        line,
        text: group.notes.clone(),
    }
}

impl NotesEditor {
    pub fn new(group: GroupRecord) -> Self {
        Self {
            is_gone: false,
            rests_on: group.notes.clone(),
            revision: group.revision,
            typed: group.notes.clone(),
            length: group.notes.chars().count(),
            put: 1,
            earlier: None,
            theirs: None,
            is_leaving: false,
            present: group,
        }
    }

    pub fn group(&self) -> GroupId {
        self.present.id
    }

    pub fn dialog(&self, number: u32) -> NotesDialog {
        NotesDialog {
            number,
            group: self.present.id.0,
            name: self.present.name.clone(),
            text: self.typed.clone(),
            put: self.put,
            theirs: self.theirs.clone(),
            is_gone: self.is_gone,
            is_leaving: self.is_leaving,
            can_save: self.can_save(),
        }
    }

    fn has_unsaved(&self) -> bool {
        self.typed != self.rests_on
    }

    pub fn keeps_unsaved(&mut self) -> bool {
        self.is_leaving |= self.has_unsaved();
        self.has_unsaved()
    }

    pub fn written(&self) -> Written {
        Written {
            group: self.present.id,
            text: self.typed.clone(),
            revision: self.revision,
        }
    }

    pub fn hear(&mut self, group: Option<&GroupRecord>) -> bool {
        let Some(group) = group else {
            self.is_gone = true;
            return false;
        };
        let has_new_notes = self.present.revision != group.revision;
        self.present.clone_from(group);
        if !has_new_notes {
            return false;
        }
        if !self.has_unsaved() {
            self.use_theirs();
        } else if self.typed == group.notes {
            self.rest_on_present();
        } else {
            self.theirs = Some(theirs(group));
        }
        true
    }

    fn rest_on_present(&mut self) {
        self.rests_on.clone_from(&self.present.notes);
        self.revision = self.present.revision;
        self.theirs = None;
        self.is_leaving &= self.has_unsaved();
    }

    fn use_theirs(&mut self) {
        let text = self.present.notes.clone();
        self.put_in(text);
        self.rest_on_present();
    }

    fn put_in(&mut self, text: String) {
        self.length = text.chars().count();
        self.earlier = Some(Earlier {
            put: self.put,
            text: std::mem::replace(&mut self.typed, text),
        });
        self.put += 1;
    }

    fn can_save(&self) -> bool {
        let is_short = self.length <= NOTES_LIMIT;
        is_short && self.theirs.is_none() && !self.is_gone && self.has_unsaved()
    }

    fn typed(&mut self, put: u32, text: &str) {
        let text = cleaned(text);
        if put == self.put {
            self.typed_on_present(text);
        } else {
            self.typed_on_earlier(put, text);
        }
    }

    fn typed_on_present(&mut self, text: String) {
        if text == self.typed {
            return;
        }
        self.length = text.chars().count();
        self.typed = text;
        self.is_leaving = false;
        if self.theirs.is_some() && self.typed == self.present.notes {
            self.rest_on_present();
        }
    }

    fn typed_on_earlier(&mut self, put: u32, text: String) {
        let earlier = self.earlier.as_ref();
        let is_untouched = earlier.is_some_and(|was| was.put == put && was.text == text);
        if is_untouched || text == self.typed {
            return;
        }
        self.put_in(text);
        self.is_leaving = false;
        if self.typed == self.present.notes {
            self.rest_on_present();
        } else {
            self.theirs = Some(theirs(&self.present));
        }
    }

    fn saved(&mut self, put: u32, text: &str) -> After {
        let is_present = put == self.put;
        self.typed(put, text);
        if is_present && self.can_save() {
            After::Saves
        } else {
            After::Stays
        }
    }

    fn left(&mut self) -> After {
        if self.is_leaving {
            self.is_leaving = false;
            return After::Stays;
        }
        if self.keeps_unsaved() {
            After::Stays
        } else {
            After::Closes
        }
    }

    pub fn take(&mut self, step: NotesStep) -> After {
        match step {
            NotesStep::Typed { put, text } => self.typed(put, &text),
            NotesStep::Save { put, text } => return self.saved(put, &text),
            NotesStep::UseTheirs if self.theirs.is_some() => self.use_theirs(),
            NotesStep::KeepMine if self.theirs.is_some() => self.rest_on_present(),
            NotesStep::UseTheirs | NotesStep::KeepMine => {}
            NotesStep::Leave => return self.left(),
            NotesStep::KeepEditing => self.is_leaving = false,
            NotesStep::Discard => return After::Closes,
        }
        After::Stays
    }
}
