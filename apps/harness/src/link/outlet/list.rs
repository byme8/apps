#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::Arc;

use super::Look;
use crate::harness::names::Names;
use crate::link::change::{Appearance, Change};
use crate::link::threads::{Dialog, Folder, ListEntry, ListItem, Note};

#[derive(Default)]
pub struct Sent {
    appearance: Option<Appearance>,
    sidebar_width: Option<u32>,
    folders: Option<Vec<Folder>>,
    is_listed: bool,
    list: Option<Vec<ListEntry>>,
    names: Option<Arc<Names>>,
    note: Option<Option<Note>>,
    dialog: Option<Option<Dialog>>,
}

impl Sent {
    pub fn changes(&mut self, look: &Look) -> Vec<Change> {
        let mut changes = Vec::new();
        let appearance = look.appearance;
        if self.appearance.replace(appearance) != Some(appearance) {
            changes.push(Change::Appearance { appearance });
        }
        let width = look.sidebar_width;
        if self.sidebar_width.replace(width) != Some(width) {
            changes.push(Change::Sidebar { width });
        }
        if self.folders.as_deref() != Some(look.folders) {
            let folders = look.folders.to_vec();
            self.folders = Some(folders.clone());
            changes.push(Change::Folders { folders });
        }
        changes.extend(self.list_changes(look));
        let names = self.names.as_ref();
        if !names.is_some_and(|names| Arc::ptr_eq(names, look.names)) {
            self.names = Some(look.names.clone());
            let titles = look.names.titles();
            changes.push(Change::Titles { titles });
        }
        if self.note.as_ref().map(Option::as_ref) != Some(look.note) {
            let note = look.note.cloned();
            self.note = Some(note.clone());
            changes.push(Change::Note { note });
        }
        if self.dialog.as_ref().map(Option::as_ref) != Some(look.dialog) {
            let dialog = look.dialog.cloned();
            self.dialog = Some(dialog.clone());
            changes.push(Change::Dialog { dialog });
        }
        changes
    }

    fn list_changes(&mut self, look: &Look) -> Vec<Change> {
        let was_listed = std::mem::replace(&mut self.is_listed, look.is_listed);
        let Some(sent) = self
            .list
            .as_deref()
            .filter(|_| was_listed == look.is_listed)
        else {
            self.list = Some(look.list.to_vec());
            return vec![Change::List {
                is_listed: look.is_listed,
                items: look.list.to_vec(),
            }];
        };
        if sent == look.list {
            return Vec::new();
        }
        let known: HashMap<&str, &ListItem> = sent
            .iter()
            .map(|entry| (entry.key.as_str(), &entry.item))
            .collect();
        let is_new = |entry: &&ListEntry| known.get(entry.key.as_str()) != Some(&&entry.item);
        let new = look.list.iter().filter(is_new).cloned();
        let mut changes: Vec<Change> = new.map(|entry| Change::ListItem { entry }).collect();
        let keys = look.list.iter().map(|entry| &entry.key);
        if !keys.clone().eq(sent.iter().map(|entry| &entry.key)) {
            let keys = keys.cloned().collect();
            changes.push(Change::ListOrder { keys });
        }
        self.list = Some(look.list.to_vec());
        changes
    }
}
