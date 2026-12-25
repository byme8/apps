mod age;
mod asking;
pub mod filter;
mod header;
pub mod keys;
mod lines;
mod menu;
pub mod model;
mod name_dialog;
mod row;
mod search;
mod state_slot;
mod view;

use std::path::PathBuf;
use std::time::Instant;

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, ListAlignment, ListState,
    Subscription, Task, Window, px,
};
use ui_kit_gpui::menu::ContextMenu;
use ui_kit_gpui::text_field::TextField;

use crate::store::record::GroupId;
use crate::thread::ThreadId;
use asking::Asking;
use filter::{Anchor, FilterPopup, FolderChoice};
use lines::Line;
use model::{GroupName, Row, Section, SectionKey};

const OVERDRAW: f32 = 240.0;

pub enum SidebarEvent {
    NewThread,
    NewThreadIn(PathBuf),
    AddFolder,
    RemoveFolder(PathBuf),
    ShowFolders(Vec<PathBuf>),
    LeaveSearch,
    Preview(ThreadId),
    Keep(ThreadId),
    Toggle(SectionKey),
    CopySession(ThreadId),
    Remove(ThreadId),
    MoveTo(ThreadId, Option<GroupId>),
    MoveToNew(ThreadId, String),
    Rename(GroupId, String),
    MoveGroup(GroupId, isize),
    Delete(GroupId),
}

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
    sections: Vec<Section>,
    groups: Vec<GroupName>,
    lines: Vec<Line>,
    active: Option<ThreadId>,
    cursor: Option<Spot>,
    focus: FocusHandle,
    scroll: ListState,
    menu: Option<(Entity<ContextMenu>, Subscription)>,
    asking: Option<Asking>,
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
            sections: Vec::new(),
            groups: Vec::new(),
            lines: Vec::new(),
            active: None,
            cursor: None,
            focus: cx.focus_handle(),
            scroll: ListState::new(0, ListAlignment::Top, px(OVERDRAW)).measure_all(),
            menu: None,
            asking: None,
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
        self.sections = search::found(&self.listed, self.search.read(cx).text());
        self.lines = lines::lines_of(&self.sections);
        self.relist(&before);
    }

    pub fn show(
        &mut self,
        sections: Vec<Section>,
        folders: Vec<FolderChoice>,
        groups: Vec<GroupName>,
        active: Option<ThreadId>,
        cx: &mut Context<Self>,
    ) {
        self.is_listed = true;
        self.listed = sections;
        self.groups = groups;
        self.show_folders(folders, cx);
        self.lay_out(cx);
        self.cursor = self.cursor.take().and_then(|spot| self.still_shown(spot));
        if self.active != active {
            self.active = active;
            self.cursor = active.and_then(|id| self.still_shown(Spot::Thread(id)));
            self.follows_cursor = true;
        }
        if std::mem::take(&mut self.follows_cursor) {
            self.reveal();
        }
        cx.notify();
    }

    fn spot(&self, line: Line) -> Option<Spot> {
        match line {
            Line::Header(at) => Some(Spot::Header(self.sections[at].key.clone())),
            Line::Thread(at, row) => Some(Spot::Thread(self.sections[at].rows[row].id)),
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
        self.sections
            .iter()
            .find(|section| section.rows.iter().any(|row| row.id == id))
            .map(|section| Spot::Header(section.key.clone()))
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

    fn toggle(&mut self, key: SectionKey, cx: &mut Context<Self>) {
        self.move_cursor(Spot::Header(key.clone()), cx);
        if self.is_searching(cx) {
            return;
        }
        cx.emit(SidebarEvent::Toggle(key));
    }

    fn open_thread(&mut self, id: ThreadId, keep: bool, cx: &mut Context<Self>) {
        self.move_cursor(Spot::Thread(id), cx);
        if self.row(id).is_none_or(|row| row.unavailable.is_some()) {
            return;
        }
        cx.emit(if keep {
            SidebarEvent::Keep(id)
        } else {
            SidebarEvent::Preview(id)
        });
    }
}
