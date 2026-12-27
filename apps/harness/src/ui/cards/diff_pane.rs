use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Context, Entity, MouseButton, SharedString, Stateful, Subscription, Task, div, prelude::*, px,
};
use ui_kit_gpui::diff_view::{DIFF_ROW_HEIGHT, DiffMode, DiffView, PreparedDiff, Side, prepare};
use ui_kit_gpui::highlight::{highlight_lines, is_ready, language_for_path};
use ui_kit_gpui::markdown_select::MarkdownText;
use ui_kit_gpui::theme::radius;

use super::diff_part::{self, Part};
use super::output::MAX_HEIGHT;
use super::tool_body::Home;
use crate::server::event::FileDiff;
use crate::ui::cite::target::{Place, Target};
use crate::ui::pane::Pane;
use crate::ui::selectable::selectable;

const FEW_ROWS: usize = (MAX_HEIGHT / DIFF_ROW_HEIGHT) as usize;
const PANEL_ROWS: usize = 200;
const COLORED_AT_ONCE_BYTES: usize = 8 * 1024;

#[derive(Clone, Copy)]
struct Drawn {
    rows: usize,
    counts: Option<(u32, u32)>,
    ready: bool,
}

pub struct DiffPane {
    home: Home,
    source: FileDiff,
    path: Entity<MarkdownText>,
    view: Entity<DiffView>,
    place: Place,
    drawn: Rc<Cell<Drawn>>,
    is_colored: Cell<bool>,
    _preparing: Option<Task<()>>,
    _watching: Subscription,
}

fn rows_height(rows: usize) -> f32 {
    rows.max(1) as f32 * DIFF_ROW_HEIGHT
}

fn show(
    view: &Entity<DiffView>,
    prepared: PreparedDiff,
    folded: bool,
    cx: &mut Context<Pane>,
) -> Drawn {
    view.update(cx, |view, cx| {
        view.set_prepared(prepared, cx);
        view.set_collapse(folded, cx);
        if view.shown_rows() > FEW_ROWS {
            view.set_collapse(true, cx);
        }
        Drawn {
            rows: view.shown_rows(),
            counts: Some(view.counts()),
            ready: true,
        }
    })
}

impl DiffPane {
    pub fn new(source: &FileDiff, home: Home, cx: &mut Context<Pane>) -> Self {
        let view = cx.new(DiffView::new);
        view.update(cx, |view, cx| view.set_mode(DiffMode::Unified, cx));
        let old = source.old.as_deref().unwrap_or_default();
        let drawn = match diff_part::changed(old, &source.new, FEW_ROWS) {
            Part::Whole => show(&view, prepare(old, &source.new), false, cx),
            Part::Lines { old, new } => Drawn {
                ready: false,
                ..show(&view, prepare(&old, &new), true, cx)
            },
            Part::Large { rows } => Drawn {
                rows,
                counts: None,
                ready: false,
            },
        };
        let drawn = Rc::new(Cell::new(drawn));
        let preparing = (!drawn.get().ready).then(|| {
            let (view, drawn, source) = (view.clone(), drawn.clone(), source.clone());
            cx.spawn(async move |pane, cx| {
                let old = source.old.unwrap_or_default();
                let prepared = cx.background_spawn(async move { prepare(&old, &source.new) });
                let prepared = prepared.await;
                let _ = pane.update(cx, |_, cx| {
                    drawn.set(show(&view, prepared, false, cx));
                    cx.notify();
                });
            })
        });
        let place = Place::default();
        let (file, tracked) = (source.path.display().to_string(), place.clone());
        let seen = drawn.clone();
        let watching = cx.observe(&view, move |pane, view, cx| {
            let last = seen.get();
            if !last.ready {
                return;
            }
            let rows = view.read(cx).shown_rows();
            if rows != last.rows {
                seen.set(Drawn { rows, ..last });
                if home == Home::Conversation {
                    pane.drawn_conversation().stay();
                }
                cx.notify();
            }
            let changed = Target::Diff {
                view: view.downgrade(),
                file: file.clone(),
                place: tracked.clone(),
            };
            pane.selection_changed(changed, cx);
        });
        Self {
            home,
            source: source.clone(),
            path: selectable("Path", source.path.display().to_string(), cx),
            view,
            place,
            drawn,
            is_colored: Cell::new(false),
            _preparing: preparing,
            _watching: watching,
        }
    }

    pub fn shows(&self, diff: &FileDiff) -> bool {
        self.source == *diff
    }

    pub fn path(&self) -> &Entity<MarkdownText> {
        &self.path
    }

    pub fn counts(&self) -> Option<(u32, u32)> {
        self.drawn.get().counts
    }

    fn color(&self, cx: &mut Context<Pane>) {
        if self.is_colored.replace(true) {
            return;
        }
        let Some(lang) = language_for_path(&self.source.path) else {
            return;
        };
        let source = self.source.clone();
        let bytes = source.old.as_ref().map_or(0, String::len) + source.new.len();
        let spans = move || {
            let old = source.old.unwrap_or_default();
            [
                (Side::Old, highlight_lines(lang, &old)),
                (Side::New, highlight_lines(lang, &source.new)),
            ]
        };
        let set = |view: &mut DiffView, spans: [_; 2], cx: &mut Context<DiffView>| {
            for (side, spans) in spans {
                view.set_spans(side, spans, cx);
            }
        };
        if bytes <= COLORED_AT_ONCE_BYTES && is_ready(lang) {
            return self.view.update(cx, |view, cx| set(view, spans(), cx));
        }
        let view = self.view.downgrade();
        cx.spawn(async move |_, cx| {
            let spans = cx.background_spawn(async move { spans() }).await;
            let _ = view.update(cx, |view, cx| set(view, spans, cx));
        })
        .detach();
    }

    pub fn render(&self, id: SharedString, cx: &mut Context<Pane>) -> Stateful<gpui::Div> {
        let Drawn { rows, ready, .. } = self.drawn.get();
        let height = rows_height(rows);
        let in_panel = self.home == Home::Panel;
        let shown = if in_panel && rows <= PANEL_ROWS {
            height
        } else {
            height.min(MAX_HEIGHT)
        };
        let pane = div()
            .id(id)
            .w_full()
            .h(px(shown))
            .rounded(px(radius::ROW))
            .overflow_hidden()
            .when(height > shown && !in_panel, |d| d.occlude());
        if !ready {
            return pane;
        }
        self.color(cx);
        pane.on_mouse_down(MouseButton::Middle, cx.listener(Pane::cite_clicked))
            .child(self.view.clone())
            .child(self.place.tracker())
    }
}
