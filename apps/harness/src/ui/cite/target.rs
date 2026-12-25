use std::cell::RefCell;
use std::rc::{Rc, Weak};

use gpui::{App, Bounds, MouseMoveEvent, Pixels, Point, WeakEntity, canvas, prelude::*};
use ui_kit_gpui::diff_view::{self, DiffView};
use ui_kit_gpui::markdown_select::MarkdownText;

use crate::thread::citation::{Citation, Side, Source};

#[derive(Clone, Default)]
pub struct Place(Rc<RefCell<Weak<Bounds<Pixels>>>>);

impl Place {
    pub fn tracker(&self) -> impl IntoElement + use<> {
        let place = self.0.clone();
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let clip = Rc::new(window.content_mask().bounds);
                place.replace(Rc::downgrade(&clip));
                window.on_mouse_event(move |_: &MouseMoveEvent, _, _, _| {
                    let _ = &clip;
                });
            },
        )
        .absolute()
        .size_0()
    }

    fn clip(&self) -> Option<Bounds<Pixels>> {
        self.0.borrow().upgrade().map(|clip| *clip)
    }
}

#[derive(Clone)]
pub enum Target {
    Reply {
        text: WeakEntity<MarkdownText>,
        by: String,
    },
    Diff {
        view: WeakEntity<DiffView>,
        file: String,
        place: Place,
    },
}

impl Target {
    pub fn is(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Reply { text: a, .. }, Self::Reply { text: b, .. }) => {
                a.entity_id() == b.entity_id()
            }
            (Self::Diff { view: a, .. }, Self::Diff { view: b, .. }) => {
                a.entity_id() == b.entity_id()
            }
            (Self::Reply { .. }, Self::Diff { .. }) | (Self::Diff { .. }, Self::Reply { .. }) => {
                false
            }
        }
    }

    pub fn selected(&self, cx: &App) -> bool {
        match self {
            Self::Reply { text: reply, .. } => reply
                .upgrade()
                .is_some_and(|reply| reply.read(cx).selected_text().is_some()),
            Self::Diff { view, .. } => view
                .upgrade()
                .and_then(|view| view.read(cx).selection())
                .is_some_and(|selection| !selection.is_empty()),
        }
    }

    pub fn citation(&self, cx: &App) -> Option<Citation> {
        let (quote, source) = match self {
            Self::Reply { text, by } => {
                let by = Some(by.clone());
                (
                    text.upgrade()?.read(cx).selected_text()?,
                    Source::Reply { by },
                )
            }
            Self::Diff { view, file, .. } => {
                let view = view.upgrade()?;
                let view = view.read(cx);
                let (side, first, last) = view.selected_lines()?;
                let side = match side {
                    diff_view::Side::Old => Side::Old,
                    diff_view::Side::New => Side::New,
                };
                view.selected_text()
                    .filter(|selected| !selected.trim().is_empty())?;
                let source = Source::diff(file, side, first, last);
                (view.selected_whole_lines()?, source)
            }
        };
        (!quote.trim().is_empty()).then(|| Citation {
            quote,
            comment: String::new(),
            source,
        })
    }

    pub fn released_at(&self, cx: &App) -> Option<Point<Pixels>> {
        match self {
            Self::Reply { text: reply, .. } => reply.upgrade()?.read(cx).selection_released_at(),
            Self::Diff { view, .. } => view.upgrade()?.read(cx).selection_released_at(),
        }
    }

    pub fn bounds(&self, cx: &App) -> Option<Bounds<Pixels>> {
        match self {
            Self::Reply { text: reply, .. } => reply.upgrade()?.read(cx).selection_bounds(),
            Self::Diff { view, place, .. } => {
                let clip = place.clip()?;
                let bounds = view.upgrade()?.read(cx).selection_bounds()?;
                Some(bounds.intersect(&clip)).filter(|shown| !shown.is_empty())
            }
        }
    }

    pub fn contains(&self, position: Point<Pixels>, cx: &App) -> bool {
        match self {
            Self::Reply { text: reply, .. } => reply
                .upgrade()
                .is_some_and(|reply| reply.read(cx).selection_contains(position)),
            Self::Diff { view, place, .. } => {
                place.clip().is_some_and(|clip| clip.contains(&position))
                    && view
                        .upgrade()
                        .is_some_and(|view| view.read(cx).selection_contains(position))
            }
        }
    }

    pub fn reveal(&self, cx: &mut App) {
        if let Self::Diff { view, .. } = self {
            let _ = view.update(cx, |view, cx| view.scroll_selection_into_view(cx));
        }
    }

    pub fn clear(&self, cx: &mut App) {
        let _ = match self {
            Self::Reply { text: reply, .. } => {
                reply.update(cx, |reply, cx| reply.clear_selection(cx))
            }
            Self::Diff { view, .. } => view.update(cx, |view, cx| view.clear_selection(cx)),
        };
    }
}
