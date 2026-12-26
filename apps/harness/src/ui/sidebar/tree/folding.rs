use gpui::{ClickEvent, Context, Div, MouseButton, Stateful, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, radius};
use ui_kit_gpui::widgets::labelled;
use ui_kit_gpui::{icons, snapshot};

use super::super::model::{Mark, Row, Section};
use super::super::{Sidebar, SidebarEvent, Spot};
use super::indent;
use crate::thread::ThreadId;

const TARGET: f32 = 20.0;
const BESIDE_TITLE: f32 = 2.0;

impl Row {
    pub fn is_folded(&self) -> bool {
        self.folded && self.below > 0
    }

    pub fn shown_mark(&self) -> Mark {
        if self.is_folded() {
            self.mark.max(self.mark_below)
        } else {
            self.mark
        }
    }
}

pub fn count_below(rows: &mut [Row]) {
    for at in 0..rows.len() {
        let level = rows[at].level;
        let below = rows[at + 1..].iter().take_while(|row| row.level > level);
        let marks: Vec<Mark> = below.map(|row| row.mark).collect();
        rows[at].below = marks.len();
        rows[at].mark_below = marks.into_iter().max().unwrap_or(Mark::None);
    }
}

pub fn shown(rows: &[Row]) -> Vec<usize> {
    let mut shown = Vec::new();
    let mut at = 0;
    while let Some(row) = rows.get(at) {
        shown.push(at);
        at += 1 + if row.is_folded() { row.below } else { 0 };
    }
    shown
}

pub fn parent_in(section: &Section, at: usize) -> Option<ThreadId> {
    let above = section.rows[..at].iter().rev();
    let mut parents = above.filter(|row| row.level < section.rows[at].level);
    parents.next().map(|row| row.id)
}

pub fn chevron(row: &Row, cx: &mut Context<Sidebar>) -> Option<Stateful<Div>> {
    if row.below == 0 {
        return None;
    }
    let p = palette();
    let (id, folded) = (row.id, row.is_folded());
    let (does, sign) = if folded {
        ("Unfold", icons::chevron(p.icon))
    } else {
        ("Fold", icons::chevron_down(p.icon))
    };
    let label = format!("{does} {}", row.title);
    let target = labelled(div().id(("thread-fold", id.0)), label.clone())
        .absolute()
        .left(px(indent(row.level) - TARGET - BESIDE_TITLE))
        .size(px(TARGET))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius::ROW))
        .hover(move |s| s.bg(p.control_active))
        .children(snapshot::control("fold", &label, true))
        .child(sign)
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        .on_click(cx.listener(move |sidebar, event: &ClickEvent, _, cx| {
            cx.stop_propagation();
            if event.click_count() == 1 {
                sidebar.fold(id, !folded, cx);
            }
        }));
    Some(target)
}

impl Sidebar {
    pub(in crate::ui::sidebar) fn fold(
        &mut self,
        id: ThreadId,
        folded: bool,
        cx: &mut Context<Self>,
    ) {
        self.move_cursor(Spot::Thread(id), cx);
        cx.emit(SidebarEvent::Fold(id, folded));
    }

    pub(in crate::ui::sidebar) fn parent_of(&self, id: ThreadId) -> Option<ThreadId> {
        self.sections.iter().find_map(|section| {
            let at = section.rows.iter().position(|row| row.id == id)?;
            parent_in(section, at)
        })
    }

    pub(in crate::ui::sidebar) fn shown_above(&self, id: ThreadId) -> Option<Spot> {
        std::iter::successors(self.parent_of(id), |id| self.parent_of(*id))
            .map(Spot::Thread)
            .find(|spot| self.line_of(spot).is_some())
    }
}
