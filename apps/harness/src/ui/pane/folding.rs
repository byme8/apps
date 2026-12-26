use gpui::{App, ListOffset, px};

use super::conversation::{Conversation, Row};
use super::runs::{self, Place};
use super::shown::{Shown, space_above};
use super::sub_agent::source::Source;
use crate::thread::transcript::Entry;
use crate::ui::cards::tool_row::LINE_HEIGHT;

const STALE: u64 = 0;

pub fn above(at: usize, entries: &[Entry]) -> f32 {
    let before = at.checked_sub(1).map(|before| &entries[before]);
    space_above(before, &entries[at])
}

fn lead(at: usize, place: Place, entries: &[Entry]) -> f32 {
    match place {
        Place::Alone | Place::Head { open: false, .. } => above(at, entries),
        Place::Head { open: true, .. } => above(at, entries) + LINE_HEIGHT,
        Place::Inside | Place::Hidden => 0.0,
    }
}

impl Row {
    fn opens_run(&self, cx: &App) -> bool {
        let joins = self.place == Place::Alone;
        let is_held = || self.shown.as_ref().is_some_and(|shown| shown.is_held(cx));
        self.in_open_run || (joins && is_held())
    }
}

impl Conversation {
    pub fn toggle_card(&mut self, at: usize) {
        if let Some(row) = self.rows.get_mut(at)
            && row.shown.as_mut().is_some_and(Shown::toggle)
        {
            row.revision = STALE;
            self.stay();
        }
    }

    pub fn toggle_run(&mut self, at: usize) {
        let place = self.rows.get(at).map(|row| row.place);
        if let Some(Place::Head { end, open }) = place {
            for row in &mut self.rows[at..end] {
                row.in_open_run = !open;
            }
            self.stay();
        }
    }

    pub(super) fn fold(&mut self, source: &Source, cx: &App) {
        let entries = source.entries;
        let is_asked = |tool: &str| !source.thread.requested(tool).is_empty();
        let mut places = vec![Place::Alone; entries.len()];
        for run in runs::of(entries, is_asked) {
            let open = self.rows[run.clone()].iter().any(|row| row.opens_run(cx));
            for at in run.clone() {
                self.rows[at].in_open_run = open;
                places[at] = Place::in_run(at, &run, open);
            }
        }
        self.hold_view(&places, entries);
        for (at, (row, place)) in self.rows.iter_mut().zip(places).enumerate() {
            if row.place != place {
                row.place = place;
                self.list.remeasure_items(at..at + 1);
            }
        }
    }

    fn hold_view(&self, places: &[Place], entries: &[Entry]) {
        let ListOffset {
            item_ix: top,
            offset_in_item,
        } = self.list.logical_scroll_top();
        let (Some(row), Some(place)) = (self.rows.get(top), places.get(top)) else {
            return;
        };
        let joins = row.place == Place::Alone && *place != Place::Alone;
        if !joins || self.list.is_following_tail() {
            return;
        }
        let is_head = |place: &Place| matches!(place, Place::Head { .. });
        let shown = match place {
            Place::Hidden => places[..top].iter().rposition(is_head).unwrap_or(top),
            Place::Alone | Place::Head { .. } | Place::Inside => top,
        };
        let moved = lead(shown, places[shown], entries) - above(top, entries);
        self.list.scroll_to(ListOffset {
            item_ix: shown,
            offset_in_item: (offset_in_item + px(moved)).max(px(0.0)),
        });
    }
}
