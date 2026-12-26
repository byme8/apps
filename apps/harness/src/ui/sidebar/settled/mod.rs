mod button;
pub(super) mod row;
mod view;

use std::path::Path;

use gpui::{Context, SharedString, Window};

use super::folder_names::folder_names;
use super::model::{self, Mark, Row, Section, SectionKey};
use super::tree::others_below;
use super::{Sidebar, SidebarEvent, Spot};
use crate::harness::Harness;
use crate::store::record::{Record, Saved};
use crate::thread::ThreadId;

pub struct SettledView {
    from: Option<Spot>,
}

pub fn settled_section(
    saved: &Saved,
    harnesses: &[Harness],
    marks: &dyn Fn(ThreadId) -> Mark,
) -> Vec<Section> {
    let threads = saved.settled_threads();
    if threads.is_empty() {
        return Vec::new();
    }
    let mut folders: Vec<&Path> = saved.known_folders();
    for record in &threads {
        if !folders.contains(&record.folder.as_path()) {
            folders.push(&record.folder);
        }
    }
    let names = folder_names(folders.into_iter());
    let others = others_below(saved);
    let row = |record: &&Record| {
        let folder = names.get(record.folder.as_path()).cloned();
        let group = saved.group_of(record.id);
        Row {
            group: group.map(|group| group.name.clone().into()),
            others_below: others.get(&record.id).copied().unwrap_or(0),
            ..model::row(record, folder, harnesses, marks)
        }
    };
    vec![Section {
        key: SectionKey::Settled,
        name: SharedString::default(),
        tooltip: None,
        collapsed: false,
        rows: threads.iter().map(row).collect(),
    }]
}

impl Sidebar {
    pub fn shows_settled(&self) -> bool {
        self.settled_view.is_some()
    }

    pub(super) fn settled_count(&self) -> usize {
        self.settled.iter().map(|section| section.rows.len()).sum()
    }

    fn turn_to(&mut self, view: Option<SettledView>, cx: &mut Context<Self>) {
        self.settled_view = view;
        self.filter = None;
        self.menu = None;
        self.search.update(cx, |field, cx| field.set_text("", cx));
        self.lay_out(cx);
        self.list_anew();
    }

    fn open_settled(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let from = self.current();
        self.turn_to(Some(SettledView { from }), cx);
        self.cursor = self.spots().into_iter().next();
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub(super) fn leave_settled(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(view) = self.settled_view.take() else {
            return;
        };
        self.turn_to(None, cx);
        self.cursor = view.from.and_then(|spot| self.still_shown(spot));
        if self.lines.is_empty() {
            cx.emit(SidebarEvent::NothingListed);
        } else {
            window.focus(&self.focus, cx);
        }
        self.reveal();
        cx.notify();
    }

    pub(super) fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_searching(cx) {
            self.clear_search(cx);
        } else {
            self.leave_settled(window, cx);
        }
    }

    pub(super) fn turn_aside(&mut self, id: ThreadId, cx: &mut Context<Self>) {
        if self.row(id).is_none_or(|row| row.is_draft) {
            return;
        }
        self.move_cursor(Spot::Thread(id), cx);
        cx.emit(if self.shows_settled() {
            SidebarEvent::BringBack(id)
        } else {
            SidebarEvent::Settle(id)
        });
    }
}
