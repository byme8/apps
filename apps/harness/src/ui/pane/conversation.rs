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
use super::replies;
use super::runs::{Place, Summary};
use super::shown::{Shown, plain};
use super::sub_agent::source::Source;
use super::view::FADE;

use crate::thread::topics::Told;
use crate::thread::transcript::{Content, Entry};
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
    pub(super) key: u64,
    pub(super) revision: u64,
    pub(super) shown: Option<Shown>,
    pub(super) place: Place,
    pub(super) in_open_run: bool,
    pub(super) ends_turn: bool,
}

impl Row {
    pub(super) fn new(entry: &Entry) -> Self {
        Self {
            key: entry.key,
            revision: entry.revision,
            shown: None,
            place: Place::Alone,
            in_open_run: false,
            ends_turn: false,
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
    pub(super) copied: Option<replies::Copied>,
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
            copied: None,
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
        source: &Source,
        folders: &[PathBuf],
        window: &mut Window,
        cx: &mut Context<Pane>,
    ) -> AnyElement {
        let now = self.now();
        let entries = source.entries;
        if let Some(preparing) = source.preparing().filter(|_| at == entries.len()) {
            return self.working_row(preparing, window);
        }
        let was_copied = entries
            .get(at)
            .is_some_and(|entry| self.was_copied(entry.key));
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
        let copied = row.ends_turn.then_some(was_copied);
        let is_in_run = row.place != Place::Alone;
        let told = source.told(entry.key);
        let names = source.thread.names();
        let content = match (row.build(entry, told, cx), &entry.content) {
            (Shown::Context(note), _) => note.render(at, cx),
            (Shown::Notes(note), _) => note.render(at, cx),
            (Shown::Reply { text, .. }, _) => replies::render(text.clone(), entry.key, copied, cx),
            (Shown::Sent(sent), _) => sent.render(at, names, cx),
            (Shown::Plain(speaker, shown), _) => inset(plain(*speaker, shown.clone())),
            (Shown::Tool(card), Content::Tool(tool)) => {
                let scene = Scene {
                    at,
                    folders,
                    asked: source.thread.requested(&tool.id),
                    in_turn: source.is_working,
                    now,
                    link: tool.linked_thread().filter(|thread| names.holds(*thread)),
                };
                card.render(tool, &scene, window, cx)
            }
            (Shown::Plan(plan), Content::Plan(steps)) => plan.render(at, steps, cx),
            (Shown::Tool(_) | Shown::Plan(_), _) => div().into_any_element(),
        };
        let content = if is_in_run { in_run(content) } else { content };
        item.child(content).into_any_element()
    }
}
