use std::path::PathBuf;
use std::time::Instant;

use gpui::{
    AnyElement, App, Context, FollowMode, ListAlignment, ListOffset, ListState, MouseButton,
    Pixels, Window, div, list, prelude::*, px,
};
use ui_kit_gpui::markdown_view::READING_WIDTH;
use ui_kit_gpui::scrollbar::scroll_area;
use ui_kit_gpui::theme::space;

use super::cards::plan;
use super::cards::tool_card::Scene;
use super::shell::Shell;
use super::shown::{Shown, plain};
use crate::thread::Thread;
use crate::thread::transcript::Content;

const OVERDRAW: f32 = 400.0;
const STALE: u64 = 0;

struct Row {
    revision: u64,
    shown: Shown,
}

pub struct Conversation {
    rows: Vec<Row>,
    list: ListState,
    started: Instant,
}

impl Conversation {
    pub fn new() -> Self {
        let list = ListState::new(0, ListAlignment::Top, px(OVERDRAW));
        list.set_follow_mode(FollowMode::Tail);
        Self {
            rows: Vec::new(),
            list,
            started: Instant::now(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn height(&self) -> Option<Pixels> {
        (!self.is_empty()).then(|| self.list.viewport_bounds().size.height)
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        self.rows.iter().find_map(|row| row.shown.selected_text(cx))
    }

    pub fn follow_end(&self) {
        self.list.set_follow_mode(FollowMode::Tail);
    }

    pub fn stay(&self) {
        self.list.pause_following_tail();
    }

    pub fn toggle_card(&mut self, at: usize) {
        if let Some(row) = self.rows.get_mut(at)
            && let Shown::Tool(card) = &mut row.shown
        {
            card.toggle();
            row.revision = STALE;
            self.stay();
        }
    }

    pub fn reveal_request(&mut self, at: usize) {
        let last = at + 1 == self.rows.len();
        let Some(row) = self.rows.get_mut(at) else {
            return;
        };
        if let Shown::Tool(card) = &mut row.shown {
            card.show_request();
            row.revision = STALE;
        }
        if last {
            self.follow_end();
        } else {
            self.list.scroll_to(ListOffset {
                item_ix: at,
                offset_in_item: px(0.0),
            });
        }
    }

    pub fn sync(&mut self, thread: &Thread, cx: &mut Context<Shell>) {
        let entries = thread.transcript().entries();
        let was_last = self.rows.len().checked_sub(1);
        for (at, entry) in entries.iter().enumerate() {
            let Some(row) = self.rows.get_mut(at) else {
                self.rows.push(Row {
                    revision: entry.revision,
                    shown: Shown::new(entry, thread, cx),
                });
                self.list.splice(at..at, 1);
                continue;
            };
            if row.revision != entry.revision {
                row.revision = entry.revision;
                row.shown.refresh(entry, thread, cx);
                self.list.remeasure_items(at..at + 1);
            }
        }
        if entries.len() < self.rows.len() {
            self.list.splice(entries.len()..self.rows.len(), 0);
            self.rows.truncate(entries.len());
        }
        let is_last = self.rows.len().checked_sub(1);
        if was_last != is_last
            && let Some(at) = was_last.min(is_last)
        {
            self.list.remeasure_items(at..at + 1);
        }
    }

    pub fn render(&self, cx: &mut Context<Shell>) -> AnyElement {
        let rows = list(
            self.list.clone(),
            cx.processor(|shell: &mut Shell, at: usize, window: &mut Window, cx| {
                shell.conversation_row(at, window, cx)
            }),
        );
        scroll_area("conversation", self.list.clone(), rows.size_full())
            .on_mouse_down(MouseButton::Middle, cx.listener(Shell::cite_clicked))
            .into_any_element()
    }

    pub fn row(
        &self,
        at: usize,
        thread: &Thread,
        folders: &[PathBuf],
        window: &mut Window,
        cx: &mut Context<Shell>,
    ) -> AnyElement {
        let entry = thread.transcript().entries().get(at);
        let (Some(row), Some(entry)) = (self.rows.get(at), entry) else {
            return div().into_any_element();
        };
        let content = match (&row.shown, &entry.content) {
            (Shown::Reply { text, .. }, _) => text.clone().into_any_element(),
            (Shown::Sent(sent), _) => sent.render(at, cx),
            (Shown::Plain(speaker, shown), _) => plain(*speaker, shown.clone()),
            (Shown::Tool(card), Content::Tool(tool)) => {
                let scene = Scene {
                    at,
                    folders,
                    asked: thread.requested(&tool.id),
                    in_turn: thread.in_turn(),
                    now: self.started.elapsed().as_secs_f64(),
                };
                card.render(tool, &scene, window, cx)
            }
            (Shown::Plan, Content::Plan(steps)) => plan::render(at, steps, cx),
            (Shown::Tool(_) | Shown::Plan, _) => div().into_any_element(),
        };
        let last = at + 1 == self.rows.len();
        div()
            .w_full()
            .flex()
            .justify_center()
            .pt(px(space::DIALOG_PAD))
            .when(last, |d| d.pb(px(space::DIALOG_PAD)))
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .max_w(px(READING_WIDTH))
                    .px(px(space::DIALOG_PAD))
                    .child(content),
            )
            .into_any_element()
    }
}
