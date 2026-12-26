use gpui::{Context, Div, SharedString, Stateful, Window, prelude::*, px};
use ui_kit_gpui::drag::{DragPreview, DropSide, EdgeScroll, drop_beside, drop_into};

use super::super::lines::Line;
use super::super::model::{Row, SectionKey};
use super::super::{Sidebar, SidebarEvent, Spot};
use crate::store::record::GroupId;
use crate::store::tree::Place;
use crate::thread::ThreadId;

const REFUSES_ALPHA: f32 = 0.4;
const AT_END: f32 = 0.5;

#[derive(Clone, Copy)]
pub enum Dragged {
    Thread(ThreadId),
    Group(GroupId),
}

pub struct DraggedThread {
    pub id: ThreadId,
    pub title: SharedString,
    pub below: usize,
}

pub struct DraggedGroup {
    pub id: GroupId,
    pub name: SharedString,
}

#[derive(Clone, Copy)]
pub enum Landing {
    Rest,
    Takes(Place),
    Reorders { by: isize },
    Refuses,
}

pub fn source(shell: Stateful<Div>, row: &Row, cx: &mut Context<Sidebar>) -> Stateful<Div> {
    let sidebar = cx.weak_entity();
    let dragged = DraggedThread {
        id: row.id,
        title: row.title.clone(),
        below: row.below,
    };
    shell.on_drag(dragged, move |dragged, offset, _, cx| {
        let _ = sidebar.update(cx, |sidebar, _| {
            sidebar.dragged = Some(Dragged::Thread(dragged.id));
        });
        let preview = DragPreview::new(dragged.title.clone()).beside(offset);
        cx.new(|_| match dragged.below {
            0 => preview,
            below => preview.detail(format!("{below} below")),
        })
    })
}

pub fn source_of_group(
    shell: Stateful<Div>,
    id: GroupId,
    name: SharedString,
    cx: &mut Context<Sidebar>,
) -> Stateful<Div> {
    let sidebar = cx.weak_entity();
    shell.on_drag(DraggedGroup { id, name }, move |dragged, offset, _, cx| {
        let count = sidebar.update(cx, |sidebar, _| {
            sidebar.dragged = Some(Dragged::Group(dragged.id));
            sidebar.count_in(dragged.id)
        });
        let preview = DragPreview::new(dragged.name.clone()).beside(offset);
        cx.new(|_| match count.unwrap_or_default() {
            0 => preview,
            1 => preview.detail("1 thread"),
            count => preview.detail(format!("{count} threads")),
        })
    })
}

pub fn receiving(content: Div, corner: f32, landing: Landing, cx: &mut Context<Sidebar>) -> Div {
    match landing {
        Landing::Rest => content,
        Landing::Refuses => content.opacity(REFUSES_ALPHA),
        Landing::Takes(place) => drop_into(
            content,
            corner,
            cx.listener(move |sidebar, dragged: &DraggedThread, _, cx| {
                sidebar.dropped(dragged.id, place, cx);
            }),
        ),
        Landing::Reorders { by } => drop_beside(
            content,
            if by < 0 {
                DropSide::Above
            } else {
                DropSide::Below
            },
            cx.listener(move |sidebar, dragged: &DraggedGroup, _, cx| {
                sidebar.reordered(dragged.id, by, cx);
            }),
        ),
    }
}

impl Sidebar {
    pub(in crate::ui::sidebar) fn landing(&self, line: Line) -> Landing {
        match self.dragged {
            None => Landing::Rest,
            Some(Dragged::Thread(id)) => self.landing_of_thread(id, line),
            Some(Dragged::Group(id)) => self.landing_of_group(id, line),
        }
    }

    fn landing_of_thread(&self, id: ThreadId, line: Line) -> Landing {
        let place = match line {
            Line::Header(at) => self.place_of(id, &self.sections[at].key),
            Line::Thread(at, row) => Some(Place::Under(self.sections[at].rows[row].id)),
            Line::Empty | Line::Settled(..) => None,
        };
        place
            .filter(|place| self.takes(id, *place))
            .map_or(Landing::Refuses, Landing::Takes)
    }

    fn landing_of_group(&self, id: GroupId, line: Line) -> Landing {
        let Line::Header(at) = line else {
            return Landing::Refuses;
        };
        let SectionKey::Group(target) = self.sections[at].key else {
            return Landing::Refuses;
        };
        let place = |id: GroupId| self.groups.iter().position(|group| group.id == id);
        match place(id).zip(place(target)) {
            Some((from, to)) if from == to => Landing::Rest,
            Some((from, to)) => Landing::Reorders {
                by: to as isize - from as isize,
            },
            None => Landing::Refuses,
        }
    }

    fn count_in(&self, group: GroupId) -> usize {
        let mut listed = self.listed.iter();
        let section = listed.find(|section| section.key == SectionKey::Group(group));
        section.map_or(0, |section| section.rows.len())
    }

    fn dropped(&mut self, id: ThreadId, place: Place, cx: &mut Context<Self>) {
        self.dragged = None;
        self.cursor = Some(Spot::Thread(id));
        self.send(SidebarEvent::MoveTo(id, place), cx);
    }

    fn reordered(&mut self, id: GroupId, by: isize, cx: &mut Context<Self>) {
        self.dragged = None;
        self.cursor = Some(Spot::Header(SectionKey::Group(id)));
        self.send(SidebarEvent::MoveGroup(id, by), cx);
    }

    fn can_scroll(&self, by: f32) -> bool {
        let end = f32::from(self.scroll.max_offset_for_scrollbar().y);
        let at = -f32::from(self.scroll.scroll_px_offset_for_scrollbar().y);
        if by < 0.0 {
            at > 0.0
        } else {
            by == 0.0 || at + AT_END < end
        }
    }

    pub fn follow_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dragged.is_none() || !cx.has_active_drag() {
            self.dragged = None;
            self.edge = EdgeScroll::default();
            return;
        }
        let view = self.scroll.viewport_bounds();
        let now = self.born.elapsed().as_secs_f64();
        let step = self.edge.step(window.mouse_position(), view, now);
        if let Some(by) = step.filter(|by| self.can_scroll(*by)) {
            self.scroll.scroll_by(px(by));
            window.request_animation_frame();
        }
    }
}
