mod drafts;
mod finding;
mod groups;
mod moving;
mod notes;
mod notes_left;
mod quitting;
mod removing;
mod returning;
mod rows;
mod settling;

use super::{MAIN, Room, support};
use crate::link::intent::{Decision, Intent};
use crate::link::threads::{Dialog, ListItem, Listed};
use crate::list::moving::place_in;
use crate::store::record::{GroupId, Saved};
use crate::store::tests::support::Scratch;
use crate::store::tree::Place;
use crate::thread::ThreadId;

impl Room {
    fn made(threads: u64, change: impl FnOnce(&mut Saved)) -> Self {
        let scratch = Scratch::new();
        let mut saved = support::saved(&scratch, threads, Some(1));
        change(&mut saved);
        Self::keeping(scratch, saved)
    }

    fn with_below(threads: u64) -> Self {
        Self::made(threads, |saved| put_below(saved, 1, 2..=threads))
    }

    fn works(&mut self, thread: u64) {
        self.goes_to(thread);
        self.starts_turn("go");
        self.to_agents();
    }

    fn shown(&mut self) -> Vec<String> {
        self.desk.refresh_list();
        let items = self.desk.listing.items.iter();
        items.map(|entry| entry.key.clone()).collect()
    }

    fn threads(&mut self) -> Vec<u64> {
        self.desk.refresh_list();
        let items = self.desk.listing.items.iter();
        let threads = items.filter_map(|entry| match &entry.item {
            ListItem::Thread(row) => Some(row.id),
            ListItem::Section { .. } | ListItem::Group(_) | ListItem::Run(_) => None,
        });
        threads.collect()
    }

    fn settled(&self) -> Vec<u64> {
        let settled = self.desk.store.saved().settled_threads();
        let mut settled: Vec<u64> = settled.iter().map(|record| record.id.0).collect();
        settled.sort_unstable();
        settled
    }

    fn parent(&self, thread: u64) -> Option<u64> {
        self.record(thread)?.parent.map(|parent| parent.0)
    }

    fn shown_under(&mut self, thread: u64) -> Option<u64> {
        self.desk.refresh_list();
        let thread = ThreadId(thread);
        let (section, at) = place_in(self.desk.listing.list_with(thread), thread)?;
        section.rows[at].parent.map(|parent| parent.0)
    }

    fn group(&self, thread: u64) -> Option<u64> {
        let group = self.desk.store.saved().group_of(ThreadId(thread));
        group.map(|group| group.id.0)
    }

    fn asked_what(&self) -> (String, Option<String>, Vec<Listed>) {
        match self.dialog() {
            Some(Dialog::Confirm {
                confirm,
                only_this,
                listed,
                ..
            }) => (confirm.clone(), only_this.clone(), listed.clone()),
            _ => panic!("no question"),
        }
    }

    fn confirms(&mut self, label: &str) {
        assert_eq!(self.asked_what().0, label);
        self.decides(Decision::Confirm);
    }

    fn number(&self) -> u32 {
        let window = self.desk.window(MAIN).expect("the window");
        window.dialog.as_ref().expect("a dialog").number
    }

    fn names(&mut self, text: &str) {
        let (dialog, text) = (self.number(), text.to_string());
        self.does(Intent::Name { dialog, text });
    }

    fn problem(&self) -> Option<String> {
        match self.dialog() {
            Some(Dialog::Name { problem, .. }) => problem.clone(),
            _ => panic!("no name dialog"),
        }
    }
}

fn put_below(saved: &mut Saved, parent: u64, threads: impl IntoIterator<Item = u64>) {
    for thread in threads {
        let placed = saved.place(ThreadId(thread), Place::Under(ThreadId(parent)));
        placed.expect("a place under the thread");
    }
}

fn grouped(saved: &mut Saved, name: &str, threads: &[u64]) -> GroupId {
    let group = saved.add_group(name.to_string());
    for thread in threads {
        saved.move_thread(ThreadId(*thread), Some(group));
    }
    group
}
