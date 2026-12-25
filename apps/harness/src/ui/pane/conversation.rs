use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, Context, FollowMode, ListAlignment, ListState, MouseButton, Pixels, Window,
    div, list, prelude::*, px,
};
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::theme::space;

use super::Pane;
use super::folding;
use super::runs::{Place, Summary};
use super::shown::{Shown, plain};
use super::view::FADE;

use crate::thread::Thread;
use crate::thread::topics::Told;
use crate::thread::transcript::{Content, Entry};
use crate::ui::cards::plan;
use crate::ui::cards::tool_card::{Scene, in_run};
use crate::ui::cards::tool_row;

const BAR: &str = "conversation-bar";
const OVERDRAW: f32 = 400.0;
const TEXT_INSET: f32 = 4.0;

fn run_line(at: usize, run: &[Entry], open: bool, cx: &mut Context<Pane>) -> AnyElement {
    let Summary { text, kind } = Summary::of(run);
    tool_row::run_line(at, text, kind, open, cx).into_any_element()
}

fn inset(text: impl IntoElement) -> AnyElement {
    div()
        .w_full()
        .min_w_0()
        .px(px(TEXT_INSET))
        .child(text)
        .into_any_element()
}

pub(super) struct Row {
    key: u64,
    pub(super) revision: u64,
    pub(super) shown: Option<Shown>,
    pub(super) place: Place,
    pub(super) in_open_run: bool,
}

impl Row {
    fn new(entry: &Entry) -> Self {
        Self {
            key: entry.key,
            revision: entry.revision,
            shown: None,
            place: Place::Alone,
            in_open_run: false,
        }
    }

    fn build(&mut self, entry: &Entry, told: &[Told], cx: &mut Context<Pane>) -> &Shown {
        self.shown
            .get_or_insert_with(|| Shown::new(entry, told, cx))
    }
}

pub struct Conversation {
    pub(super) rows: Vec<Row>,
    pub(super) list: ListState,
    pub(super) is_working: bool,
    started: Instant,
    covered: Rc<Cell<Pixels>>,
}

impl Conversation {
    pub fn new() -> Self {
        let list = ListState::new(0, ListAlignment::Top, px(OVERDRAW));
        list.set_follow_mode(FollowMode::Tail);
        Self {
            rows: Vec::new(),
            list,
            is_working: false,
            started: Instant::now(),
            covered: Rc::default(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    pub fn height(&self) -> Option<Pixels> {
        let viewport = self.list.viewport_bounds().size.height;
        (!self.is_empty()).then(|| (viewport - self.covered.get()).max(px(0.0)))
    }

    pub fn covered(&self) -> Rc<Cell<Pixels>> {
        self.covered.clone()
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        let mut shown = self.rows.iter().filter_map(|row| row.shown.as_ref());
        shown.find_map(|shown| shown.selected_text(cx))
    }

    pub fn follow_end(&self) {
        self.list.set_follow_mode(FollowMode::Tail);
    }

    pub fn stay(&self) {
        self.list.pause_following_tail();
    }

    pub fn sync(&mut self, thread: &Thread, cx: &mut Context<Pane>) {
        let entries = thread.transcript().entries();
        let was_last = self.rows.last().map(|row| row.key);
        self.drop_removed(entries);
        for (at, (row, entry)) in self.rows.iter_mut().zip(entries).enumerate() {
            if row.revision != entry.revision {
                row.revision = entry.revision;
                if let Some(shown) = &mut row.shown {
                    shown.refresh(entry, thread.told_at(entry.key), cx);
                }
                self.list.remeasure_items(at..at + 1);
            }
        }
        let known = self.rows.len();
        if known < entries.len() {
            self.rows.extend(entries[known..].iter().map(Row::new));
            self.list.splice(known..known, entries.len() - known);
        }
        if was_last != self.rows.last().map(|row| row.key) {
            let ends = [known.checked_sub(1), self.rows.len().checked_sub(1)];
            for at in ends.into_iter().flatten() {
                self.list.remeasure_items(at..at + 1);
            }
        }
        self.show_working(thread.preparing().is_some());
        self.fold(thread, cx);
    }

    fn drop_removed(&mut self, entries: &[Entry]) {
        let mut at = 0;
        while let Some(row) = self.rows.get(at) {
            let wanted = entries.get(at).map(|entry| entry.key);
            if wanted == Some(row.key) {
                at += 1;
                continue;
            }
            let kept = self.rows[at..]
                .iter()
                .position(|row| Some(row.key) == wanted);
            let end = kept.map_or(self.rows.len(), |after| at + after);
            self.rows.drain(at..end);
            self.list.splice(at..end, 0);
            if at < self.rows.len() {
                self.list.remeasure_items(at..at + 1);
            }
        }
    }

    pub fn render(&self, cx: &mut Context<Pane>) -> AnyElement {
        let rows = list(
            self.list.clone(),
            cx.processor(|pane: &mut Pane, at: usize, window: &mut Window, cx| {
                pane.conversation_row(at, window, cx)
            }),
        );
        let covered = f32::from(self.covered.get());
        let bar = scrollbar(BAR, self.list.clone()).end_cut(covered + FADE);
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(rows.size_full().pb(px(covered + space::GUTTER)))
            .child(bar)
            .on_mouse_down(MouseButton::Middle, cx.listener(Pane::cite_clicked))
            .into_any_element()
    }

    pub fn row(
        &mut self,
        at: usize,
        thread: &Thread,
        folders: &[PathBuf],
        window: &mut Window,
        cx: &mut Context<Pane>,
    ) -> AnyElement {
        let now = self.now();
        let entries = thread.transcript().entries();
        if let Some(preparing) = thread.preparing().filter(|_| at == entries.len()) {
            return self.working_row(preparing, window);
        }
        let (Some(row), Some(entry)) = (self.rows.get_mut(at), entries.get(at)) else {
            return div().into_any_element();
        };
        let (above, line) = match row.place {
            Place::Hidden => return div().into_any_element(),
            Place::Inside => (0.0, None),
            Place::Alone => (folding::above(at, entries), None),
            Place::Head { end, open } => {
                let line = run_line(at, &entries[at..end], open, cx);
                (folding::above(at, entries), Some(line))
            }
        };
        let item = div()
            .w_full()
            .min_w_0()
            .px(px(space::GUTTER))
            .pt(px(above))
            .children(line);
        if matches!(row.place, Place::Head { open: false, .. }) {
            return item.into_any_element();
        }
        let is_in_run = row.place != Place::Alone;
        let told = thread.told_at(entry.key);
        let content = match (row.build(entry, told, cx), &entry.content) {
            (Shown::Context(note), _) => note.render(at, cx),
            (Shown::Reply { text, .. }, _) => inset(text.clone()),
            (Shown::Sent(sent), _) => sent.render(at, cx),
            (Shown::Plain(speaker, shown), _) => inset(plain(*speaker, shown.clone())),
            (Shown::Tool(card), Content::Tool(tool)) => {
                let scene = Scene {
                    at,
                    folders,
                    asked: thread.requested(&tool.id),
                    in_turn: thread.in_turn(),
                    now,
                };
                card.render(tool, &scene, window, cx)
            }
            (Shown::Plan, Content::Plan(steps)) => plan::render(at, steps, cx),
            (Shown::Tool(_) | Shown::Plan, _) => div().into_any_element(),
        };
        let content = if is_in_run { in_run(content) } else { content };
        item.child(content).into_any_element()
    }
}
