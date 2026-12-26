use super::App;
use crate::flow::{Filter, Flow, Kind};

#[derive(Clone, Copy, PartialEq)]
pub enum Undo {
    OwnStep,
    WholeDrag,
    WithPrevious,
}

impl App {
    pub fn edit_filters(&mut self, id: u64, undo: Undo, change: impl FnOnce(&mut Vec<Filter>)) {
        let Some(track) = self.project.track(id) else {
            return;
        };
        let current = self.filters_of(track);
        let mut filters = current.to_vec();
        change(&mut filters);
        if filters == current {
            return;
        }
        let linked = self.linked_filters(&track.flow).to_vec();
        match undo {
            Undo::OwnStep => self.snapshot(),
            Undo::WholeDrag => self.begin_edit(),
            Undo::WithPrevious => self.dirty = true,
        }
        if let Some(track) = self.project.track_mut(id) {
            track.flow.set_filters(filters, &linked);
        }
    }

    pub fn edit_kind(&mut self, id: u64, index: usize, undo: Undo, change: impl FnOnce(&mut Kind)) {
        self.edit_filters(id, undo, |filters| {
            if let Some(filter) = filters.get_mut(index) {
                change(&mut filter.kind);
            }
        });
    }

    pub fn switch_filter(&mut self, id: u64, index: usize) {
        self.edit_filters(id, Undo::OwnStep, |filters| {
            if let Some(filter) = filters.get_mut(index) {
                filter.enabled = !filter.enabled;
            }
        });
    }

    pub fn move_filter(&mut self, id: u64, from: usize, to: usize) {
        self.edit_filters(id, Undo::OwnStep, |filters| {
            if from.max(to) < filters.len() {
                filters.swap(from, to);
            }
        });
        self.ui.cards.follow(id, from, to);
    }

    pub fn remove_filter(&mut self, id: u64, index: usize) {
        self.edit_filters(id, Undo::OwnStep, |filters| {
            if index < filters.len() {
                filters.remove(index);
            }
        });
        self.ui.cards.close();
    }

    pub fn add_filter(&mut self, id: u64, kind: Kind) {
        self.edit_filters(id, Undo::OwnStep, |filters| filters.push(kind.into()));
        let last = self.project.track(id).map(|t| self.filters_of(t).len());
        if let Some(last) = last.and_then(|count| count.checked_sub(1)) {
            self.ui.cards.open(id, last);
        }
    }

    pub fn reset_flow(&mut self, id: u64) {
        let is_changed = |flow: &Flow| flow.changes.is_some();
        if self.project.track(id).is_some_and(|t| is_changed(&t.flow)) {
            self.with_track(id, |t| t.flow.changes = None);
        }
    }

    pub fn measured_together(&self, id: u64) -> usize {
        let Some(track) = self.project.track(id) else {
            return 0;
        };
        let source = self.project.resolve(&track.source);
        self.project
            .tracks
            .iter()
            .filter(|t| t.id != id && self.project.resolve(&t.source) == source)
            .count()
    }
}
