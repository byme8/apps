mod actions;
mod row;

use std::sync::Arc;

use gpui::{
    AnyElement, App, Context, Empty, EventEmitter, Focusable, Role, ScrollHandle, Window, div,
    prelude::*, px, relative,
};
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::widgets::{labelled, labelled_as, row_action, tip};
use ui_kit_gpui::{dialog, scrollbar};

use crate::harness::names::Names;
use crate::thread::message::Message;
use crate::thread::queue::Queue;
use row::{Edited, Row};

const WIDEST: f32 = 0.8;
const EDGE_ALPHA: f32 = 0.4;
const BUBBLE_LINE: f32 = 20.0;
const BUBBLE_GAP: f32 = 12.0;
const ACTIONS_ABOVE: f32 = 4.0;
const ACTIONS_RIGHT: f32 = 4.0;
const SHARE_OF_WINDOW: f32 = 0.3;
const HELD: &str = "Nothing is sent until you press Send next.";
const HELD_FROM_AGENT: &str = "This goes out when you press Send next, or after your next message.";
const HELD_TAKEN: &str =
    "The agent may have got this before it broke off. Send next sends it again.";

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
    names: Arc<Names>,
    is_held: bool,
    starts_with_taken: bool,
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

    pub fn show(
        &mut self,
        queue: &Queue,
        names: &Arc<Names>,
        allowed: Allowed,
        cx: &mut Context<Self>,
    ) -> bool {
        let is_changed = !queue.messages().eq(&self.messages);
        let is_renamed = !Arc::ptr_eq(names, &self.names);
        let is_same = self.is_held == queue.is_held()
            && self.starts_with_taken == queue.starts_with_taken()
            && self.editing == queue.editing()
            && self.allowed == allowed;
        if is_same && !is_changed && !is_renamed {
            return false;
        }
        if is_changed {
            self.messages = queue.messages().cloned().collect();
        }
        if is_changed || is_renamed {
            let messages = self.messages.iter();
            self.rows = messages.map(|message| Row::new(message, names)).collect();
            self.names = names.clone();
        }
        self.is_held = queue.is_held();
        self.starts_with_taken = queue.starts_with_taken();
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
        let why = if self.starts_with_taken {
            HELD_TAKEN
        } else if self.is_from_agent(0) {
            HELD_FROM_AGENT
        } else {
            HELD
        };
        let send_next = row_action("queue-send-next", "Send next", can_send);
        let send_next = labelled(send_next, "Send next")
            .tooltip(tip(refused.unwrap_or_else(|| why.to_string())))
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
                    .tooltip(tip(why))
                    .child(self.waiting()),
            )
            .child(send_next)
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
