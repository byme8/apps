use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

use super::Desk;
use super::talk::Talk;
use super::timers::Purpose;
use super::windows::Window;
use crate::link::change::Shape;
use crate::link::outlet::outlets::Outlets;
use crate::link::outlet::parts::Parts;
use crate::link::outlet::{Look, Outlet};
use crate::link::shown::{Beside, row};
use crate::link::standing::{Composed, Standing};
use crate::link::threads::Note;
use crate::store::pages::PageFile;
use crate::thread::transcript::changes::Changes;

const SIDEBAR_WIDTH: f32 = 256.0;

impl Desk {
    pub(super) fn show(&mut self) {
        self.timers.clear(Purpose::Show);
        self.shown_at = Instant::now();
        self.refresh_list();
        self.follow_facts();
        self.follow_by_hand();
        self.show_details();
        self.follow_side_panels();
        let note = self.note();
        for at in 0..self.windows.len() {
            self.unwatch_left(self.windows[at].name);
            let window = &mut self.windows[at];
            let Some(mut outlet) = window.outlet.take() else {
                continue;
            };
            let thread = window.thread();
            if let Some(talk) = thread.and_then(|thread| self.talks.get_mut(&thread)) {
                talk.draw();
            }
            let is_there = match &mut outlet {
                Outlets::Main(outlet) => self.show_in(&self.windows[at], outlet, note.as_ref()),
                Outlets::Further(outlet) => self.show_further(self.windows[at].name, outlet),
            };
            self.windows[at].outlet = is_there.then_some(outlet);
        }
        self.show_guests();
        self.mind_unsaved_sharing();
        self.console_told();
        let outlets = self.windows.iter().filter_map(|w| w.outlet.as_ref());
        if let Some(due) = outlets.filter_map(Outlets::body_due).min() {
            self.timers.set(Purpose::Bodies, due);
        }
    }

    fn show_in(&self, window: &Window, outlet: &mut Outlet, note: Option<&Note>) -> bool {
        let talk = window.thread().and_then(|thread| self.talks.get(&thread));
        let (no_shape, no_bodies) = (Arc::<Shape>::default(), BTreeMap::new());
        let no_changes = Changes::default();
        let sub_agent = window.open.as_ref();
        let sub_agent = sub_agent.and_then(|scope| scope.sub_agent.as_deref());
        let view = talk.and_then(|talk| talk.view(sub_agent));
        let (data, shelf) = (self.store.folder(), &self.shelf);
        outlet.show(&Look {
            appearance: self.follower.appearance(),
            sidebar_width: self.sidebar_width(),
            folders: &self.listing.folders,
            is_listed: self.store.is_listed(),
            list: &self.listing.items,
            names: &self.names,
            note,
            dialog: window.dialog.as_ref().map(|asking| &asking.dialog),
            parts: &self.parts_of(window),
            head: window.head.as_ref(),
            standing: &talk.map_or_else(Standing::default, Talk::standing),
            composed: &talk.map_or_else(Composed::default, |talk| talk.draft.composed()),
            scope: window.open.as_ref(),
            entries: view.as_ref().map_or(&[], |view| view.entries),
            changes: view.as_ref().map_or(&no_changes, |view| view.changes),
            shape: view.as_ref().map_or(&no_shape, |view| view.shape),
            draw: &|entry| match talk {
                Some(talk) => talk.row_in(sub_agent, entry, || {
                    let (thread, entry) = (talk.id(), entry.key);
                    shelf.address_of(&PageFile { thread, entry }.path(data))
                }),
                None => row(&entry.content, Beside::default()),
            },
            drawn: &|key| talk.map_or(0, |talk| talk.drawn_in(sub_agent, key)),
            bodies: view.as_ref().map_or(&no_bodies, |view| view.bodies),
        })
    }

    fn parts_of(&self, window: &Window) -> Parts {
        Parts {
            together: self.together_of(window),
            board: self.board_of_apparatus(window.thread()),
            large: self.large_of(window),
            around: self.around_of(window),
            composing: self.composing_of(window),
            limits: self.limits_shown(),
            panel: self.panel_of(window),
            panel_height: self.terminal_height(),
            device: self.device_question(),
        }
    }

    fn sidebar_width(&self) -> u32 {
        let saved = self.store.saved().sidebar_width;
        saved.unwrap_or(SIDEBAR_WIDTH).round() as u32
    }
}
