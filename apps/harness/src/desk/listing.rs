use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use super::around::sub_agent::working;
use super::board::cards::{Card, Column};
use super::talk::Talk;
use super::together::View;
use super::windows::Window;
use super::{Desk, WindowName};
use crate::harness::names::Names;
use crate::link::around::board::{BoardCard, BoardLanes};
use crate::link::around::together::Placed;
use crate::link::threads::{Folder, Head, ListEntry};
use crate::list::items::{self, Runs};
use crate::list::model::{self, Mark, Row, Section, folder_choices, folder_name, title_of};
use crate::list::moving::place_in;
use crate::list::search::found;
use crate::list::settled::settled_section;
use crate::list::tree::groups_of;
use crate::store::record::Record;
use crate::store::standing::Standing;
use crate::thread::ThreadId;
use crate::thread::state::State;

#[derive(Default)]
pub struct Listing {
    marks: BTreeMap<ThreadId, Mark>,
    runs: Runs,
    pub(super) columns: Option<BTreeMap<ThreadId, Column>>,
    pub(super) cards: BTreeMap<ThreadId, Card>,
    pub(super) board: Arc<Vec<BoardCard>>,
    pub(super) folded: Vec<BoardCard>,
    pub(super) lanes: Arc<BoardLanes>,
    made_of: Option<u64>,
    made_for: Option<View>,
    listed: Vec<Section>,
    unlisted: Vec<Section>,
    settled: Vec<Section>,
    pub items: Vec<ListEntry>,
    pub folders: Vec<Folder>,
    #[cfg(test)]
    pub made: u32,
}

impl Listing {
    pub fn count_settled(&self) -> usize {
        self.settled.iter().map(|section| section.rows.len()).sum()
    }

    pub fn list_with(&self, thread: ThreadId) -> &[Section] {
        if place_in(&self.listed, thread).is_some() {
            &self.listed
        } else {
            &self.unlisted
        }
    }

    fn row(&self, thread: ThreadId) -> Option<(&Row, &Section)> {
        let place = place_in(self.list_with(thread), thread);
        let (section, at) = place.or_else(|| place_in(&self.settled, thread))?;
        Some((&section.rows[at], section))
    }
}

pub(super) fn mark_of(talk: &Talk) -> Mark {
    let thread = &talk.thread;
    if matches!(thread.state(), State::Failed(_)) {
        Mark::Failed
    } else if !thread.permissions().is_empty() {
        Mark::Waiting
    } else if !thread.questions().is_empty() {
        Mark::Asking
    } else if thread.is_busy() {
        Mark::Working
    } else if talk.holds_message() && !talk.is_waiting() {
        Mark::Held
    } else {
        Mark::None
    }
}

pub(super) fn mark_with(record: Option<&Record>, loaded: Option<Mark>) -> Mark {
    let has_failed = record.is_some_and(|record| record.standing == Standing::Failed);
    let holds = record.is_some_and(|record| {
        record.standing != Standing::Waiting && !record.unsent.queue.is_empty()
    });
    match loaded {
        None | Some(Mark::None | Mark::Held) if has_failed => Mark::Failed,
        Some(mark) => mark,
        None if holds => Mark::Held,
        None => Mark::None,
    }
}

impl Desk {
    pub(super) fn mark_changed(&mut self, thread: ThreadId) {
        let mark = self.talks.get(&thread).map(mark_of);
        let before = match mark {
            Some(mark) => self.listing.marks.insert(thread, mark),
            None => self.listing.marks.remove(&thread),
        };
        let runs = self.talks.get(&thread).map(working);
        let runs = runs.filter(|runs| !runs.is_empty());
        let runs_before = match runs.clone() {
            Some(runs) => self.listing.runs.insert(thread, runs),
            None => self.listing.runs.remove(&thread),
        };
        if before != mark || runs_before != runs || self.has_new_card(thread) {
            self.listing.made_of = None;
        }
    }

    pub(super) fn list_is_old(&mut self) {
        self.listing.made_of = None;
    }

    pub(super) fn is_unknown(&self, record: &Record) -> bool {
        let is_known = self.harnesses.iter().any(|h| h.id == record.harness);
        !self.harnesses.is_empty() && !is_known
    }

    pub(super) fn tell_names(&mut self) {
        let threads = self.store.saved().threads.iter();
        let started = threads.filter(|record| record.started);
        let named = started.map(|record| (record.id, title_of(record).to_string()));
        let names = Names::new(&self.harnesses, named).led_by(self.store.saved().apparatus.main);
        if *self.names == names {
            return;
        }
        self.names = Arc::new(names);
        for talk in self.talks.values_mut() {
            talk.know(self.names.clone());
        }
    }

    pub(super) fn refresh_list(&mut self) {
        if !self.store.is_listed() {
            return;
        }
        if self.listing.made_of != Some(self.store.version()) {
            self.follow_columns();
            self.tell_names();
            self.make_sections();
            self.make_board();
            self.follow_list();
            self.listing.made_of = Some(self.store.version());
            self.listing.made_for = None;
            #[cfg(test)]
            {
                self.listing.made += 1;
            }
        }
        self.make_items();
    }

    fn make_items(&mut self) {
        let view = self.view_of(WindowName::Main);
        if self.listing.made_for.as_ref() == Some(&view) {
            return;
        }
        let all = if view.is_settled {
            &self.listing.settled
        } else {
            &self.listing.listed
        };
        let shown = found(all, &view.search);
        let groups = &self.store.saved().groups;
        let is_whole = !view.is_settled && view.search.trim().is_empty();
        self.listing.items = if is_whole {
            items::items(&shown, groups, &self.listing.runs)
        } else {
            items::items(&shown, groups, &Runs::new())
        };
        self.listing.made_for = Some(view);
    }

    fn make_sections(&mut self) {
        let saved = self.store.saved();
        let groups = groups_of(saved);
        for (thread, talk) in &mut self.talks {
            let group = groups.get(thread).and_then(|group| saved.group(*group));
            talk.heed_notes(group);
            talk.heed_symbols(saved.symbols_from(talk.folder()).is_some());
        }
        let records = saved.threads.iter();
        let marks: HashMap<ThreadId, Mark> = records
            .map(|record| (record.id, self.mark_of_record(record)))
            .collect();
        let mark = |thread: ThreadId| marks.get(&thread).copied().unwrap_or(Mark::None);
        let listed = model::sections(saved, &self.harnesses, &mark);
        let settled = settled_section(saved, &self.harnesses, &mark);
        let is_shown = |thread: ThreadId| {
            place_in(&listed, thread).is_some() || place_in(&settled, thread).is_some()
        };
        let mut open = self.windows.iter().filter_map(Window::thread);
        let has_hidden = !saved.filtered_folders().is_empty()
            && open.any(|thread| Some(thread) != saved.apparatus.main && !is_shown(thread));
        self.listing.unlisted = if has_hidden {
            model::sections_in(saved, &[], &self.harnesses, &mark)
        } else {
            Vec::new()
        };
        self.listing.folders = items::folders(saved, &listed);
        self.listing.listed = listed;
        self.listing.settled = settled;
        self.make_heads();
    }

    fn make_heads(&mut self) {
        let heads: Vec<Option<Head>> = self
            .windows
            .iter()
            .map(|window| window.thread().and_then(|thread| self.head_of(thread)))
            .collect();
        for (window, head) in self.windows.iter_mut().zip(heads) {
            window.head = head;
        }
    }

    fn mark_of_record(&self, record: &Record) -> Mark {
        mark_with(Some(record), self.listing.marks.get(&record.id).copied())
    }

    pub(super) fn mark(&self, thread: ThreadId) -> Mark {
        let loaded = self.listing.marks.get(&thread).copied();
        mark_with(self.store.thread(thread), loaded)
    }

    fn head_of(&self, thread: ThreadId) -> Option<Head> {
        let record = self.store.thread(thread)?;
        let saved = self.store.saved();
        let known = folder_choices(saved);
        let known = known.into_iter().find(|known| known.path == record.folder);
        let folder = known.map_or_else(|| folder_name(&record.folder), |known| known.name);
        let shown = self.listing.row(thread);
        Some(Head {
            thread: thread.0,
            title: title_of(record).to_string(),
            folder: folder.to_string(),
            path: record.folder.display().to_string(),
            is_draft: !record.started,
            has_session: record.session.is_some(),
            asks_before_removal: shown.is_some_and(|(row, _)| row.asks_before_removal()),
            unknown_agent: self.is_unknown(record).then(|| record.harness.clone()),
            placed: shown.map_or_else(Placed::default, |(row, section)| Placed::of(row, section)),
            place: self.place_of(record),
        })
    }
}
