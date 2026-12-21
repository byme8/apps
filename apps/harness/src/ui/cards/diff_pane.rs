use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Context, Entity, MouseButton, SharedString, Stateful, Subscription, Task, div, prelude::*, px,
};
use ui_kit_gpui::diff_view::{DIFF_ROW_HEIGHT, DiffMode, DiffView, PreparedDiff, prepare};
use ui_kit_gpui::theme::{palette, radius};

use super::diff_part::{self, Part};
use super::output::MAX_HEIGHT;
use crate::server::event::FileDiff;
use crate::ui::cite::target::{Place, Target};
use crate::ui::shell::Shell;

const FEW_ROWS: usize = (MAX_HEIGHT / DIFF_ROW_HEIGHT) as usize;

#[derive(Clone, Copy)]
struct Drawn {
    rows: usize,
    counts: Option<(u32, u32)>,
    ready: bool,
}

pub struct DiffPane {
    source: FileDiff,
    view: Entity<DiffView>,
    place: Place,
    drawn: Rc<Cell<Drawn>>,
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
    cx: &mut Context<Shell>,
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
    pub fn new(source: &FileDiff, cx: &mut Context<Shell>) -> Self {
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
            cx.spawn(async move |shell, cx| {
                let old = source.old.unwrap_or_default();
                let prepared = cx.background_spawn(async move { prepare(&old, &source.new) });
                let prepared = prepared.await;
                let _ = shell.update(cx, |_, cx| {
                    drawn.set(show(&view, prepared, false, cx));
                    cx.notify();
                });
            })
        });
        let place = Place::default();
        let (file, tracked) = (source.path.display().to_string(), place.clone());
        let seen = drawn.clone();
        let watching = cx.observe(&view, move |shell, view, cx| {
            let last = seen.get();
            if !last.ready {
                return;
            }
            let rows = view.read(cx).shown_rows();
            if rows != last.rows {
                seen.set(Drawn { rows, ..last });
                shell.conversation.stay();
                cx.notify();
            }
            let changed = Target::Diff {
                view: view.downgrade(),
                file: file.clone(),
                place: tracked.clone(),
            };
            shell.selection_changed(changed, cx);
        });
        Self {
            source: source.clone(),
            view,
            place,
            drawn,
            _preparing: preparing,
            _watching: watching,
        }
    }

    pub fn shows(&self, diff: &FileDiff) -> bool {
        self.source == *diff
    }

    pub fn path(&self) -> String {
        self.source.path.display().to_string()
    }

    pub fn counts(&self) -> Option<(u32, u32)> {
        self.drawn.get().counts
    }

    pub fn render(&self, id: SharedString, cx: &mut Context<Shell>) -> Stateful<gpui::Div> {
        let Drawn { rows, ready, .. } = self.drawn.get();
        let height = rows_height(rows);
        let pane = div()
            .id(id)
            .w_full()
            .h(px(height.min(MAX_HEIGHT)))
            .rounded(px(radius::ROW))
            .overflow_hidden()
            .when(height > MAX_HEIGHT, |d| d.occlude());
        if !ready {
            return pane.bg(palette().raised);
        }
        pane.on_mouse_down(MouseButton::Middle, cx.listener(Shell::cite_clicked))
            .child(self.view.clone())
            .child(self.place.tracker())
    }
}
