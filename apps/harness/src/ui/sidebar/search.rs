use gpui::{
    Context, Div, Entity, Focusable, MouseButton, MouseDownEvent, Stateful, Window, div,
    prelude::*, px, transparent_black,
};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::{palette, radius, space};
use ui_kit_gpui::widgets::{icon_button, labelled, tip};
use ui_kit_gpui::{glyph, icons};

use super::keys::{RowDown, RowUp};
use super::lines::SIDE_MARGIN;
use super::model::{Row, Section};
use super::name_dialog::Naming;
use super::{Opening, Sidebar, SidebarEvent, Spot};
use crate::ui::new_thread::NEW_THREAD_TIP;

pub(super) const KEY_CONTEXT: &str = "HarnessThreadSearch";
const NEW_GROUP: &str = "New group";
const PAD: f32 = 7.0;
const GAP: f32 = 8.0;
const BETWEEN: f32 = 4.0;
const GLASS: f32 = 16.0;
const CLEAR: f32 = 20.0;
const CROSS: f32 = 12.0;

fn holds(row: &Row, section: &Section, words: &[String]) -> bool {
    let folder = row.folder.as_deref().unwrap_or_default();
    let group = row.group.as_deref().unwrap_or(&section.name);
    let text = format!("{} {folder} {group} {}", row.title, row.agent).to_lowercase();
    words.iter().all(|word| text.contains(word))
}

pub(super) fn found(sections: &[Section], query: &str) -> Vec<Section> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return sections.to_vec();
    }
    let mut found: Vec<Section> = Vec::new();
    for section in sections {
        let rows = section
            .rows
            .iter()
            .filter(|row| holds(row, section, &words));
        let rows: Vec<Row> = rows
            .map(|row| Row {
                level: 0,
                below: 0,
                ..row.clone()
            })
            .collect();
        if !rows.is_empty() {
            found.push(Section {
                collapsed: false,
                rows,
                ..section.clone()
            });
        }
    }
    found
}

pub(super) fn field(cx: &mut Context<Sidebar>) -> Entity<TextField> {
    cx.new(|cx| {
        TextField::new(cx)
            .bare()
            .reading()
            .with_placeholder("Search")
            .with_label("Search threads")
    })
}

impl Sidebar {
    pub fn has_focus(&self, window: &Window, cx: &gpui::App) -> bool {
        self.focus.contains_focused(window, cx) || self.search.read(cx).is_focused(window)
    }

    pub fn enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.lines.is_empty() {
            window.focus(&self.search.focus_handle(cx), cx);
            return;
        }
        self.cursor = self.current().or_else(|| self.spots().into_iter().next());
        self.reveal();
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub(super) fn is_searching(&self, cx: &gpui::App) -> bool {
        !self.search.read(cx).text().trim().is_empty()
    }

    pub(super) fn search_event(
        &mut self,
        _: &Entity<TextField>,
        event: &TextFieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TextFieldEvent::Changed => self.searched(cx),
            TextFieldEvent::Submit => {
                if let Some(Spot::Thread(id)) = self.current().filter(|_| self.is_searching(cx)) {
                    self.open_thread(id, Opening::Enter, cx);
                    self.clear_search(cx);
                }
            }
            TextFieldEvent::Cancel if self.search.read(cx).text().is_empty() => {
                if self.shows_settled() {
                    self.leave_settled(window, cx);
                } else {
                    cx.emit(SidebarEvent::LeaveSearch);
                }
            }
            TextFieldEvent::Cancel => self.clear_search(cx),
        }
    }

    fn searched(&mut self, cx: &mut Context<Self>) {
        self.lay_out(cx);
        let first = self.threads_shown().into_iter().next();
        let kept = self.cursor.take().filter(|_| self.shows_settled());
        self.cursor = if self.is_searching(cx) {
            first
        } else {
            kept.or(first.filter(|_| self.shows_settled()))
        };
        self.reveal();
        cx.notify();
    }

    pub(super) fn clear_search(&mut self, cx: &mut Context<Self>) {
        self.search.update(cx, |field, cx| field.set_text("", cx));
        self.searched(cx);
    }

    pub(super) fn threads_shown(&self) -> Vec<Spot> {
        let mut spots = self.spots();
        spots.retain(|spot| matches!(spot, Spot::Thread(_)));
        spots
    }

    fn step_found(&mut self, by: isize, cx: &mut Context<Self>) {
        let spots = self.threads_shown();
        let current = self.current();
        let at = spots.iter().position(|spot| Some(spot) == current.as_ref());
        let last = spots.len().saturating_sub(1);
        let next = at.map_or(0, |at| at.saturating_add_signed(by).min(last));
        if let Some(spot) = spots.into_iter().nth(next) {
            self.move_cursor(spot, cx);
        }
    }

    pub(super) fn search_box(&self, window: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = palette();
        let is_focused = self.search.read(cx).is_focused(window);
        let clear = self.is_searching(cx).then(|| {
            labelled(
                icon_button("clear-thread-search", glyph::X, None, true),
                "Clear thread search",
            )
            .size(px(CLEAR))
            .text_size(px(CROSS))
            .on_click(cx.listener(|sidebar, _, window, cx| {
                sidebar.clear_search(cx);
                window.focus(&sidebar.search.focus_handle(cx), cx);
            }))
        });
        div()
            .id("thread-search")
            .key_context(KEY_CONTEXT)
            .on_action(cx.listener(|sidebar, _: &RowUp, _, cx| sidebar.step_found(-1, cx)))
            .on_action(cx.listener(|sidebar, _: &RowDown, _, cx| sidebar.step_found(1, cx)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|sidebar, _: &MouseDownEvent, window, cx| {
                    window.prevent_default();
                    window.focus(&sidebar.search.focus_handle(cx), cx);
                }),
            )
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(px(GAP))
            .h(px(space::WIDE_BUTTON_HEIGHT))
            .px(px(PAD))
            .rounded(px(radius::ROW))
            .border_1()
            .border_color(if is_focused {
                p.primary
            } else {
                transparent_black().into()
            })
            .when(is_focused, |d| d.bg(p.control_hover))
            .hover(move |s| s.bg(p.control_hover))
            .cursor_text()
            .child(icons::glyph(glyph::MAGNIFYING_GLASS, GLASS, p.icon, cx))
            .child(div().flex_1().min_w_0().child(self.search.clone()))
            .children(clear)
    }

    pub(super) fn tools(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let new_thread = labelled(
            icon_button(
                "sidebar-new-thread",
                glyph::NOTE_PENCIL,
                None,
                self.is_listed,
            ),
            "New thread",
        )
        .tooltip(tip(NEW_THREAD_TIP))
        .when(self.is_listed, |b| {
            b.on_click(cx.listener(|_, _, _, cx| cx.emit(SidebarEvent::NewThread)))
        });
        let new_group = labelled(
            icon_button("sidebar-new-group", glyph::LIST_PLUS, None, self.is_listed),
            NEW_GROUP,
        )
        .tooltip(tip(NEW_GROUP))
        .when(self.is_listed, |b| {
            b.on_click(cx.listener(|sidebar, _, window, cx| {
                sidebar.ask_name(Naming::New(None), window, cx);
            }))
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(BETWEEN))
            .p(px(SIDE_MARGIN))
            .child(self.search_box(window, cx))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .child(self.filter_button(cx))
                    .child(new_group)
                    .child(new_thread),
            )
    }
}
