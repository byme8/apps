mod row;

use gpui::{
    AnyElement, App, Context, Empty, EventEmitter, Focusable, Role, ScrollHandle, Window, div,
    prelude::*, px, relative,
};
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::widgets::{
    icon_button, labelled, labelled_as, quiet_glyph_button, row_action, tip,
};
use ui_kit_gpui::{dialog, glyph, scrollbar};

use crate::thread::message::Message;
use crate::thread::queue::Queue;
use row::{Edited, Row};

const WIDEST: f32 = 0.8;
const EDGE_ALPHA: f32 = 0.4;
const BUBBLE_LINE: f32 = 20.0;
const BUBBLE_GAP: f32 = 12.0;
const ACTIONS_ABOVE: f32 = 4.0;
const ACTIONS_RIGHT: f32 = 4.0;
const ACTION_HEIGHT: f32 = 24.0;
const ACTION_GAP: f32 = 2.0;
const SHARE_OF_WINDOW: f32 = 0.3;
const HELD: &str = "Nothing is sent until you press Send next.";

pub enum QueueEvent {
    Edit(usize),
    Typed(String),
    Keep(String),
    Restore,
    SteerNow(usize),
    Remove(usize),
    SendNext,
}

#[derive(Default, PartialEq, Eq)]
pub struct Allowed {
    pub has_steering: bool,
    pub steer: bool,
    pub send_next: bool,
    pub refused: Option<String>,
}

#[derive(Default)]
pub struct QueueList {
    messages: Vec<Message>,
    rows: Vec<Row>,
    is_held: bool,
    editing: Option<usize>,
    allowed: Allowed,
    edited: Option<Edited>,
    scroll: ScrollHandle,
}

impl EventEmitter<QueueEvent> for QueueList {}

impl QueueList {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self::default()
    }

    pub fn show(&mut self, queue: &Queue, allowed: Allowed, cx: &mut Context<Self>) -> bool {
        let is_changed = !queue.messages().eq(&self.messages);
        let is_same = self.is_held == queue.is_held()
            && self.editing == queue.editing()
            && self.allowed == allowed;
        if is_same && !is_changed {
            return false;
        }
        if is_changed {
            self.messages = queue.messages().cloned().collect();
            self.rows = self.messages.iter().map(Row::new).collect();
        }
        self.is_held = queue.is_held();
        self.editing = queue.editing();
        self.allowed = allowed;
        match self.editing.and_then(|at| self.messages.get(at)) {
            None => self.edited = None,
            Some(message) if self.edited.is_none() => {
                self.edited = Some(Edited::new(message, cx));
            }
            Some(_) => {}
        }
        cx.notify();
        is_changed
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        if let Some(edited) = &self.edited {
            window.focus(&edited.field.focus_handle(cx), cx);
        }
    }

    fn waiting(&self) -> String {
        let count = self.rows.len();
        if self.is_held {
            format!("{count} waiting, held")
        } else {
            format!("{count} waiting")
        }
    }

    fn held(&self, cx: &mut Context<Self>) -> AnyElement {
        let can_send = self.allowed.send_next;
        let refused = self.allowed.refused.clone();
        let send_next = row_action("queue-send-next", "Send next", can_send);
        let send_next = labelled(send_next, "Send next")
            .tooltip(tip(refused.unwrap_or_else(|| HELD.to_string())))
            .when(can_send, |b| {
                b.on_click(cx.listener(|_, _, _, cx| cx.emit(QueueEvent::SendNext)))
            });
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_end()
            .gap(px(space::ITEM_X))
            .pr(px(ACTIONS_RIGHT))
            .child(
                div()
                    .id("queue-count")
                    .min_w_0()
                    .truncate()
                    .text_size(px(text::SMALL))
                    .line_height(px(text::LINE_SMALL))
                    .text_color(palette().text_dim)
                    .tooltip(tip(HELD))
                    .child(self.waiting()),
            )
            .child(send_next)
            .into_any_element()
    }

    fn actions(&self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let number = at + 1;
        let can_edit = self.editing.is_none();
        let can_steer = self.allowed.steer;
        let icon = |id: &'static str, glyph: char, name: &str, enabled: bool| {
            labelled(
                icon_button((id, at), glyph, None, enabled),
                format!("{name} waiting message {number}"),
            )
            .size(px(ACTION_HEIGHT))
            .tooltip(tip(name.to_string()))
        };
        let steer = self.allowed.has_steering.then(|| {
            let id = ("queue-steer", at);
            let steer = quiet_glyph_button(id, glyph::ARROW_UP, "Steer now", can_steer)
                .h(px(ACTION_HEIGHT))
                .text_size(px(text::SMALL));
            labelled(steer, format!("Steer waiting message {number} now")).when(can_steer, |b| {
                b.on_click(cx.listener(move |_, _, _, cx| cx.emit(QueueEvent::SteerNow(at))))
            })
        });
        let edit = icon("queue-edit", glyph::PENCIL_SIMPLE, "Edit", can_edit).when(can_edit, |b| {
            b.on_click(cx.listener(move |_, _, _, cx| cx.emit(QueueEvent::Edit(at))))
        });
        let remove = icon("queue-remove", glyph::X, "Remove", true)
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(QueueEvent::Remove(at))));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(ACTION_GAP))
            .pr(px(ACTIONS_RIGHT))
            .children(steer)
            .child(edit)
            .child(remove)
            .into_any_element()
    }

    fn row(&self, at: usize, row: &Row, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        if self.editing == Some(at)
            && let Some(edited) = &self.edited
        {
            return div()
                .flex_none()
                .w_full()
                .child(edited.field.clone())
                .into_any_element();
        }
        let attached = row.attached.clone().map(|attached| {
            div()
                .text_size(px(text::SMALL))
                .line_height(px(text::LINE_SMALL))
                .child(attached)
        });
        let bubble = div()
            .min_w_0()
            .max_w(relative(WIDEST))
            .px(px(space::INSET_PAD))
            .py(px(space::INSET_PAD_Y))
            .rounded(px(radius::COMPOSER))
            .border_1()
            .border_dashed()
            .border_color(theme::tint(p.text_dim, EDGE_ALPHA))
            .text_size(px(text::READING))
            .line_height(px(BUBBLE_LINE))
            .text_color(p.text_dim)
            .when(!row.text.is_empty(), |d| d.child(row.text.clone()))
            .children(attached);
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .items_end()
            .gap(px(ACTIONS_ABOVE))
            .child(bubble)
            .child(self.actions(at, cx))
            .into_any_element()
    }
}

impl Render for QueueList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.rows.is_empty() {
            return Empty.into_any_element();
        }
        let scrolls = self.scroll.max_offset().y > px(0.0);
        let rows: Vec<_> = self
            .rows
            .iter()
            .enumerate()
            .map(|(at, row)| self.row(at, row, cx))
            .collect();
        let rows = div()
            .flex_none()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(BUBBLE_GAP))
            .when(scrolls, |d| d.pr(px(scrollbar::HIT_WIDTH)))
            .children(rows);
        let held = self.is_held.then(|| self.held(cx));
        labelled_as(div().id("queue"), Role::Group, self.waiting())
            .flex_initial()
            .w_full()
            .min_w_0()
            .min_h_0()
            .max_h(window.viewport_size().height * SHARE_OF_WINDOW)
            .flex()
            .flex_col()
            .gap(px(space::INSET_PAD_Y))
            .pb(px(space::CARD_PAD))
            .text_size(px(text::BODY))
            .line_height(px(text::LINE_BODY))
            .children(held)
            .child(dialog::body("queue-rows", &self.scroll, rows))
            .into_any_element()
    }
}
