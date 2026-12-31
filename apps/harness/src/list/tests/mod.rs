mod asking;
mod folders;
mod marks;
mod rows;
mod trees;
mod words;

use std::path::{Path, PathBuf};

use super::items::{Runs, items};
use super::model::{Mark, sections};
use crate::link::threads::{ListEntry, ListItem, ThreadItem};
use crate::store::record::Saved;
use crate::store::tests::support::record;
use crate::thread::ThreadId;

fn two_folders() -> Saved {
    let mut saved = Saved::starting_at(4);
    let folders = [(1, "/work/a"), (2, "/work/b"), (3, "/work/a")];
    saved.threads = folders.map(|(id, folder)| record(id, folder)).to_vec();
    saved
}

fn listed_with(saved: &Saved, marks: &dyn Fn(ThreadId) -> Mark) -> Vec<ListEntry> {
    items(&sections(saved, &[], marks), &saved.groups, &Runs::new())
}

fn listed(saved: &Saved) -> Vec<ListEntry> {
    listed_with(saved, &|_| Mark::None)
}

fn keys(list: &[ListEntry]) -> Vec<&str> {
    list.iter().map(|entry| entry.key.as_str()).collect()
}

fn thread(list: &[ListEntry], id: u64) -> &ThreadItem {
    let mut threads = list.iter().filter_map(|entry| match &entry.item {
        ListItem::Thread(thread) => Some(thread),
        ListItem::Section { .. } | ListItem::Group(_) | ListItem::Run(_) => None,
    });
    threads
        .find(|thread| thread.id == id)
        .expect("a row of the thread")
}

fn path(folder: &str) -> PathBuf {
    Path::new(folder).to_path_buf()
}
