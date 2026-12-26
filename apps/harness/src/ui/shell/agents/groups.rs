use gpui::Context;

use super::{Caller, done, place, quoted, refused, title_of};
use crate::harness::names::Names;
use crate::store::groups::{NOTES_LIMIT, NotesProblem};
use crate::store::record::{GroupId, GroupRecord, NotesSeen, Saved};
use crate::thread::ThreadId;
use crate::thread::context::note::grouped;
use crate::thread::message::Sender;
use crate::ui::shell::Shell;

const NO_GROUP_MADE: &str = "so no group was made";
const NOTHING_CHANGED: &str = "so nothing was changed";
const NOTHING_READ: &str = "so nothing was read";
const LONGEST_NAME: usize = 80;

pub struct Change<'a> {
    pub name: Option<&'a str>,
    pub notes: Option<&'a str>,
    pub revision: Option<u64>,
}

struct Named {
    name: Option<String>,
    answer: String,
}

fn checked<'a>(name: &'a str, so: &str) -> Result<&'a str, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(format!("The name is empty, {so}."));
    }
    if name.chars().count() > LONGEST_NAME || name.contains(['\n', '\r']) {
        return Err(format!(
            "A name has one line of at most {LONGEST_NAME} characters, {so}."
        ));
    }
    Ok(name)
}

fn writer(group: &GroupRecord, names: &Names) -> String {
    match &group.notes_by {
        Some(by) => format!("thread {}, {}", by.thread.0, quoted(names.sender(by))),
        None => "the user".to_string(),
    }
}

fn read(group: &GroupRecord, names: &Names) -> String {
    let name = quoted(&group.name);
    let GroupRecord {
        notes, revision, ..
    } = group;
    if notes.is_empty() {
        return format!("{name} has no notes. Revision {revision}.");
    }
    let by = writer(group, names);
    format!("The notes of {name}, revision {revision}, last changed by {by}:\n\n{notes}")
}

fn renamed(saved: &Saved, group: &GroupRecord, name: &str) -> Result<Named, String> {
    let name = checked(name, NOTHING_CHANGED)?;
    let before = quoted(&group.name);
    if group.name == name {
        return Ok(Named {
            name: None,
            answer: format!("The group is already called {before}."),
        });
    }
    let taken = saved.group_named(name).filter(|other| other.id != group.id);
    if let Some(taken) = taken {
        let taken = quoted(&taken.name);
        return Err(format!(
            "There is already a group {taken}, {NOTHING_CHANGED}."
        ));
    }
    Ok(Named {
        name: Some(name.to_string()),
        answer: format!("The group {before} is now called {}.", quoted(name)),
    })
}

fn noted(
    group: &GroupRecord,
    notes: &str,
    read: Option<u64>,
    name: &str,
    is_own: bool,
    names: &Names,
) -> Result<String, String> {
    let Some(read) = read else {
        return Err(format!(
            "Give the revision of the notes that you read, {NOTHING_CHANGED}. Call edit_group with the group alone to read them."
        ));
    };
    let text = group.checked_notes(notes, read).map_err(|why| match why {
        NotesProblem::TooLong(length) => format!(
            "The notes have {} characters and may have {}, {NOTHING_CHANGED}.",
            grouped(length),
            grouped(NOTES_LIMIT)
        ),
        NotesProblem::Outdated | NotesProblem::Missing => format!(
            "The notes were changed since you read them, by {}, and are at revision {} now, {NOTHING_CHANGED}. Read them again and work your change into them.",
            writer(group, names),
            group.revision
        ),
    })?;
    if text == group.notes {
        let revision = group.revision;
        return Ok(format!("The notes say this already. Revision {revision}."));
    }
    let name = quoted(name);
    let revision = group.revision + 1;
    if text.is_empty() {
        return Ok(format!("Removed the notes of {name}. Revision {revision}."));
    }
    let readers = if is_own {
        "the other threads of the group"
    } else {
        "its threads"
    };
    Ok(format!(
        "Changed the notes of {name}. They are at revision {revision} now, and {readers} get them with their next message."
    ))
}

impl Shell {
    fn may_group(&self, caller: ThreadId, so: &str) -> Result<(), String> {
        if self.leaving.is_some() {
            return Err(format!("Harness is closing, {so}."));
        }
        match self.store.thread(caller) {
            Some(_) => Ok(()),
            None => Err(format!("This thread is not in Harness any more, {so}.")),
        }
    }

    fn group_made(
        &mut self,
        caller: ThreadId,
        name: &str,
        cx: &mut Context<Self>,
    ) -> Result<String, String> {
        self.may_group(caller, NO_GROUP_MADE)?;
        let name = checked(name, NO_GROUP_MADE)?;
        let saved = self.store.saved();
        if let Some(group) = saved.group_named(name) {
            let threads = match saved.threads_in(group.id) {
                0 => "no threads".to_string(),
                1 => "1 thread".to_string(),
                count => format!("{count} threads"),
            };
            let name = quoted(&group.name);
            return Ok(format!(
                "There is already a group {name}, with {threads}. Use it."
            ));
        }
        self.regroup(cx, |saved| saved.add_group(name.to_string()));
        let name = quoted(name);
        Ok(format!(
            "Created the group {name}. It has no threads and no notes yet; the notes are at revision 0."
        ))
    }

    fn group_edited(
        &mut self,
        caller: ThreadId,
        group: &str,
        change: &Change,
        cx: &mut Context<Self>,
    ) -> Result<String, String> {
        let is_reading = change.name.is_none() && change.notes.is_none();
        let so = if is_reading {
            NOTHING_READ
        } else {
            NOTHING_CHANGED
        };
        self.may_group(caller, so)?;
        let saved = self.store.saved();
        let Some(present) = saved.group_named(group) else {
            return Err(place::no_group(saved, group.trim(), so));
        };
        let names = self.names.borrow().clone();
        if is_reading {
            return Ok(read(present, &names));
        }
        let named = change.name.map(|name| renamed(saved, present, name));
        let named = named.transpose()?;
        let new_name = named.as_ref().and_then(|named| named.name.clone());
        let name = new_name.as_deref().unwrap_or(&present.name);
        let own = saved.group_of(caller);
        let is_own = own.is_some_and(|own| own.id == present.id);
        let noted = change
            .notes
            .map(|notes| noted(present, notes, change.revision, name, is_own, &names));
        let noted = noted.transpose()?;
        let (id, revision) = (present.id, present.revision);
        let by = self.store.thread(caller).map(|record| Sender {
            thread: record.id,
            title: title_of(record),
        });
        self.regroup(cx, |saved| {
            if let Some(name) = new_name {
                saved.rename_group(id, name);
            }
            if let Some(notes) = change.notes {
                let _ = saved.change_notes(id, notes, revision, by);
            }
        });
        if change.notes.is_some() && is_own {
            self.wrote_notes(caller, id, cx);
        }
        let answers = named.map(|named| named.answer).into_iter().chain(noted);
        Ok(answers.collect::<Vec<_>>().join(" "))
    }

    fn wrote_notes(&self, writer: ThreadId, group: GroupId, cx: &mut Context<Self>) {
        let group = self.store.saved().group(group);
        let written = group.filter(|group| !group.notes.is_empty());
        let seen = written.map(|group| NotesSeen {
            group: group.id,
            revision: group.revision,
        });
        if let Some(pane) = self.panes.get(&writer) {
            pane.update(cx, |pane, cx| pane.wrote_notes(seen, cx));
        }
    }

    pub(super) fn create_group_called(
        &mut self,
        caller: Caller,
        name: &str,
        cx: &mut Context<Self>,
    ) {
        let made = self.group_made(caller.thread, name, cx);
        self.answer_call(caller, made.map_or_else(refused, done));
    }

    pub(super) fn edit_group_called(
        &mut self,
        caller: Caller,
        group: &str,
        change: &Change,
        cx: &mut Context<Self>,
    ) {
        let edited = self.group_edited(caller.thread, group, change, cx);
        self.answer_call(caller, edited.map_or_else(refused, done));
    }
}
