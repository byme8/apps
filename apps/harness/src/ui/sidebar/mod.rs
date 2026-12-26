mod age;
mod asking;
mod drafts;
mod event;
pub mod filter;
mod folder_names;
mod header;
pub mod keys;
mod lines;
mod menu;
pub mod model;
mod name_dialog;
mod row;
mod search;
pub mod settled;
mod state_slot;
mod tree;
mod view;

use std::time::Instant;

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, ListAlignment, ListState,
    Subscription, Task, Window, px,
};
use ui_kit_gpui::drag::EdgeScroll;
use ui_kit_gpui::menu::ContextMenu;
use ui_kit_gpui::text_field::TextField;

use crate::thread::ThreadId;
use asking::Asking;
pub use event::{Opening, SidebarEvent};
use filter::{Anchor, FilterPopup, FolderChoice};
use lines::Line;
use model::{GroupName, Row, Section, SectionKey};
use settled::SettledView;
use tree::dragging::Dragged;
pub use tree::moving::OfferedParent;

const OVERDRAW: f32 = 240.0;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Spot {
    Header(SectionKey),
    Thread(ThreadId),
}

pub struct Sidebar {
    search: Entity<TextField>,
    folders: Vec<FolderChoice>,
    filter: Option<FilterPopup>,
    filter_anchor: Anchor,
    listed: Vec<Section>,
    unlisted: Vec<Section>,
    settled: Vec<Section>,
    settled_view: Option<SettledView>,
    sections: Vec<Section>,
    groups: Vec<GroupName>,
    lines: Vec<Line>,
    active: Option<ThreadId>,
    cursor: Option<Spot>,
    focus: FocusHandle,
    scroll: ListState,
    menu: Option<(Entity<ContextMenu>, Subscription)>,
    asking: Option<Asking>,
    dragged: Option<Dragged>,
    edge: EdgeScroll,
    follows_cursor: bool,
    is_laid_out: bool,
    is_listed: bool,
    born: Instant,
    _minutes: Task<()>,
    _search_events: Subscription,
}

impl EventEmitter<SidebarEvent> for Sidebar {}

impl Focusable for Sidebar {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Sidebar {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = search::field(cx);
        let search_events = cx.subscribe_in(&search, window, Self::search_event);
        Self {
            search,
            folders: Vec::new(),
            filter: None,
            filter_anchor: Anchor::default(),
            listed: Vec::new(),
            unlisted: Vec::new(),
            settled: Vec::new(),
            settled_view: None,
            sections: Vec::new(),
            groups: Vec::new(),
            lines: Vec::new(),
            active: None,
            cursor: None,
            focus: cx.focus_handle().tab_stop(true),
            scroll: ListState::new(0, ListAlignment::Top, px(OVERDRAW)).measure_all(),
            menu: None,
            asking: None,
            dragged: None,
            edge: EdgeScroll::default(),
            follows_cursor: false,
            is_laid_out: false,
            is_listed: false,
            born: Instant::now(),
            _minutes: age::redraw_each_minute(cx),
            _search_events: search_events,
        }
    }

    fn lay_out(&mut self, cx: &App) {
        let before = self.shown_spots();
        let all = if self.shows_settled() {
            &self.settled
        } else {
            &self.listed
        };
        self.sections = search::found(all, self.search.read(cx).text());
        self.lines = lines::lines_of(&self.sections);
        self.relist(&before);
    }

    pub fn show(
        &mut self,
        sections: Vec<Section>,
        settled: Vec<Section>,
        folders: Vec<FolderChoice>,
        groups: Vec<GroupName>,
        active: Option<ThreadId>,
        cx: &mut Context<Self>,
    ) {
        self.is_listed = true;
        self.listed = sections;
        self.settled = settled;
        self.groups = groups;
        self.show_folders(folders, cx);
        let line = self.cursor.as_ref().and_then(|spot| self.line_of(spot));
        self.lay_out(cx);
        let kept = self.cursor.take().and_then(|spot| self.still_shown(spot));
        self.cursor = kept.or_else(|| self.spot_near(line?));
        if self.active != active {
            self.active = active;
            let shown = active.and_then(|id| self.still_shown(Spot::Thread(id)));
            self.cursor = shown.or(self.cursor.take());
            self.follows_cursor = true;
        }
        if std::mem::take(&mut self.follows_cursor) {
            self.reveal();
        }
        cx.notify();
    }

    pub fn keep_unlisted(&mut self, sections: Vec<Section>) {
        self.unlisted = sections;
    }

    pub fn follow_cursor(&mut self) {
        self.follows_cursor = true;
    }

    fn spot_near(&self, line: usize) -> Option<Spot> {
        let mut upwards = self.lines.iter().take(line + 1).rev();
        upwards.find_map(|line| self.spot(*line))
    }

    fn spot(&self, line: Line) -> Option<Spot> {
        match line {
            Line::Header(at) => Some(Spot::Header(self.sections[at].key.clone())),
            Line::Thread(at, row) | Line::Settled(at, row) => {
                Some(Spot::Thread(self.sections[at].rows[row].id))
            }
            Line::Empty => None,
        }
    }

    fn spots(&self) -> Vec<Spot> {
        self.lines
            .iter()
            .filter_map(|line| self.spot(*line))
            .collect()
    }

    fn line_of(&self, spot: &Spot) -> Option<usize> {
        self.lines
            .iter()
            .position(|line| self.spot(*line).as_ref() == Some(spot))
    }

    fn still_shown(&self, spot: Spot) -> Option<Spot> {
        if self.line_of(&spot).is_some() {
            return Some(spot);
        }
        let Spot::Thread(id) = spot else {
            return None;
        };
        let header = || {
            let mut sections = self.sections.iter();
            let section = sections.find(|section| section.rows.iter().any(|row| row.id == id))?;
            Some(Spot::Header(section.key.clone()))
        };
        self.shown_above(id).or_else(header)
    }

    fn current(&self) -> Option<Spot> {
        let active = || self.still_shown(Spot::Thread(self.active?));
        self.cursor.clone().or_else(active)
    }

    fn move_cursor(&mut self, spot: Spot, cx: &mut Context<Self>) {
        self.cursor = Some(spot);
        self.reveal();
        cx.notify();
    }

    fn row(&self, id: ThreadId) -> Option<&Row> {
        let mut rows = self.sections.iter().flat_map(|section| &section.rows);
        rows.find(|row| row.id == id)
    }

    fn known_row(&self, id: ThreadId) -> Option<&Row> {
        let sections = self.listed.iter().chain(&self.unlisted);
        let sections = sections.chain(&self.settled);
        let mut rows = sections.flat_map(|section| &section.rows);
        rows.find(|row| row.id == id)
    }

    fn toggle(&mut self, key: SectionKey, cx: &mut Context<Self>) {
        self.move_cursor(Spot::Header(key.clone()), cx);
        if self.is_searching(cx) {
            return;
        }
        cx.emit(SidebarEvent::Toggle(key));
    }

    fn open_thread(&mut self, id: ThreadId, by: Opening, cx: &mut Context<Self>) {
        self.move_cursor(Spot::Thread(id), cx);
        if self.row(id).is_none_or(|row| row.unavailable.is_some()) {
            return;
        }
        cx.emit(SidebarEvent::Open { thread: id, by });
    }
}
