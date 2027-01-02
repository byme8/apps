use std::path::PathBuf;

use super::record::{GroupId, GroupRecord, Saved};
use super::tree::Place;
use crate::thread::ThreadId;
use crate::thread::message::Sender;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameProblem {
    Empty,
    Taken,
}

pub fn checked_name<'a>(
    name: &str,
    mut others: impl Iterator<Item = &'a str>,
) -> Result<String, NameProblem> {
    let name = name.trim();
    if name.is_empty() {
        return Err(NameProblem::Empty);
    }
    let wanted = name.to_lowercase();
    if others.any(|other| other.to_lowercase() == wanted) {
        return Err(NameProblem::Taken);
    }
    Ok(name.to_string())
}

pub const NOTES_LIMIT: usize = 16_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotesProblem {
    Missing,
    Outdated,
    TooLong(usize),
}

pub fn cleaned(text: &str) -> String {
    if text.trim().is_empty() {
        return String::new();
    }
    text.replace("\r\n", "\n").replace('\r', "\n")
}

impl GroupRecord {
    pub fn checked_notes(&self, text: &str, revision: u64) -> Result<String, NotesProblem> {
        if revision != self.revision {
            return Err(NotesProblem::Outdated);
        }
        let text = cleaned(text);
        let length = text.chars().count();
        if length > NOTES_LIMIT {
            return Err(NotesProblem::TooLong(length));
        }
        Ok(text)
    }
}

impl Saved {
    pub fn change_notes(
        &mut self,
        id: GroupId,
        text: &str,
        revision: u64,
        by: Option<Sender>,
    ) -> Result<(), NotesProblem> {
        let mut groups = self.groups.iter_mut();
        let group = groups.find(|group| group.id == id);
        let group = group.ok_or(NotesProblem::Missing)?;
        let text = group.checked_notes(text, revision)?;
        if text != group.notes {
            group.notes = text;
            group.revision += 1;
            group.notes_by = by;
        }
        Ok(())
    }

    pub fn check_name(&self, name: &str, except: Option<GroupId>) -> Result<String, NameProblem> {
        let others = self.groups.iter().filter(|g| Some(g.id) != except);
        checked_name(name, others.map(|g| g.name.as_str()))
    }

    pub fn group(&self, id: GroupId) -> Option<&GroupRecord> {
        self.groups.iter().find(|group| group.id == id)
    }

    pub fn group_named(&self, name: &str) -> Option<&GroupRecord> {
        let wanted = name.trim().to_lowercase();
        let mut groups = self.groups.iter();
        groups.find(|group| group.name.to_lowercase() == wanted)
    }

    pub fn is_group_empty(&self, id: GroupId) -> bool {
        let mut started = self.threads.iter().filter(|r| r.started && !r.is_main);
        !started.any(|record| record.group == Some(id))
    }

    pub fn threads_in(&self, id: GroupId) -> usize {
        let trees = self.trees().into_iter();
        let own = trees.filter(|tree| tree.root().group == Some(id));
        own.map(|tree| tree.branches.len()).sum()
    }

    pub fn folder_of_group(&self, id: GroupId) -> Option<PathBuf> {
        let trees = self.trees().into_iter();
        let own = trees.filter(|tree| tree.root().group == Some(id));
        let threads = own.flat_map(|tree| tree.branches);
        let latest = threads.max_by_key(|branch| (branch.record.used, branch.record.id.0))?;
        Some(latest.record.folder.clone())
    }

    pub fn add_group(&mut self, name: String) -> GroupId {
        let id = GroupId(self.next);
        self.next += 1;
        self.groups.push(GroupRecord {
            id,
            name: name.trim().to_string(),
            collapsed: false,
            notes: String::new(),
            revision: 0,
            notes_by: None,
        });
        id
    }

    pub fn rename_group(&mut self, id: GroupId, name: String) {
        if let Some(group) = self.groups.iter_mut().find(|g| g.id == id) {
            group.name = name.trim().to_string();
        }
    }

    pub fn move_group(&mut self, id: GroupId, by: isize) {
        let Some(from) = self.groups.iter().position(|g| g.id == id) else {
            return;
        };
        let last = self.groups.len() as isize - 1;
        let to = (from as isize + by).clamp(0, last) as usize;
        let group = self.groups.remove(from);
        self.groups.insert(to, group);
    }

    pub fn delete_group(&mut self, id: GroupId) {
        self.groups.retain(|g| g.id != id);
        self.forget_group_boards();
        for thread in &mut self.threads {
            if thread.group == Some(id) {
                thread.group = None;
            }
        }
    }

    pub fn move_thread(&mut self, id: ThreadId, group: Option<GroupId>) {
        let _ = self.place(id, group.map_or(Place::Folder, Place::Group));
    }
}
