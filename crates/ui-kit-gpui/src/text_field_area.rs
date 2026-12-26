use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, AvailableSpace, Bounds, ContentMask, Element, ElementId, Entity, GlobalElementId,
    LayoutId, PaintQuad, Pixels, Point, Style, Window, fill, point, px, relative, size,
};

use crate::scrollbar::ScrollSource;
use crate::text_field::{CARET_WIDTH, TextField};
use crate::text_field_element::{display_runs, paint_input_and_drag};
use crate::text_field_rows::{Wrapped, row_count};
use crate::theme::palette;

pub const NEWLINE_SELECTION_WIDTH: f32 = 4.0;

#[derive(Clone, Default)]
pub struct TextScroll(Rc<Cell<(Pixels, Pixels)>>);

impl TextScroll {
    pub(crate) fn y(&self) -> Pixels {
        self.0.get().0
    }

    pub(crate) fn max(&self) -> Pixels {
        self.0.get().1
    }

    pub(crate) fn set(&self, y: Pixels, max: Pixels) {
        self.0
            .set((y.clamp(px(0.0), max.max(px(0.0))), max.max(px(0.0))));
    }
}

impl ScrollSource for TextScroll {
    fn offset(&self) -> Point<Pixels> {
        point(px(0.0), -self.y())
    }

    fn max_offset(&self) -> Point<Pixels> {
        point(px(0.0), self.max())
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        self.set(-offset.y, self.max());
    }
}

pub(crate) fn wrap_width(width: Pixels) -> Pixels {
    (width - px(CARET_WIDTH)).max(px(1.0))
}

pub(crate) struct AreaElement {
    pub field: Entity<TextField>,
}

pub(crate) struct AreaPrepaint {
    wrapped: Rc<Wrapped>,
    origin: Point<Pixels>,
    cursor: Option<PaintQuad>,
    bands: Vec<PaintQuad>,
}

impl Element for AreaElement {
    type RequestLayoutState = ();
    type PrepaintState = AreaPrepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let field = self.field.read(cx);
        let (min, max) = field.multiline.unwrap_or((1, 1));
        let (text, runs, font_size) = display_runs(field, window);
        let line_height = window.line_height();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let id = window.request_measured_layout(style, move |known, available, window, _| {
            let width = known.width.or(match available.width {
                AvailableSpace::Definite(w) => Some(w),
                _ => None,
            });
            let rows = width
                .and_then(|w| {
                    window
                        .text_system()
                        .shape_text(text.clone(), font_size, &runs, Some(wrap_width(w)), None)
                        .ok()
                })
                .map_or(min, |lines| row_count(&lines));
            size(
                width.unwrap_or(px(0.0)),
                line_height * rows.clamp(min, max) as f32,
            )
        });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let p = palette();
        let field = self.field.read(cx);
        let empty = field.content.is_empty();
        let selected = field.selected_range.clone();
        let cursor = field.cursor_offset();
        let (text, runs, font_size) = display_runs(field, window);
        let line_height = window.line_height();
        let wrapped = Wrapped::shape(
            window.text_system(),
            text,
            &runs,
            font_size,
            wrap_width(bounds.size.width),
            line_height,
        );
        let caret = if empty {
            point(px(0.0), px(0.0))
        } else {
            wrapped.caret_at(cursor, field.is_at_row_end())
        };
        let view = bounds.size.height;
        let max = (wrapped.height() - view).max(px(0.0));
        let mut y = field.scroll_y.y();
        if field.caret_seen != Some((cursor, field.content.len())) {
            if caret.y < y {
                y = caret.y;
            }
            if caret.y + line_height > y + view {
                y = caret.y + line_height - view;
            }
        }
        field.scroll_y.set(y, max);
        let origin = point(bounds.left(), bounds.top() - field.scroll_y.y());
        let (bands, cursor) = if selected.is_empty() || empty {
            let at = Bounds::new(origin + caret, size(px(CARET_WIDTH), line_height));
            (Vec::new(), Some(fill(at, p.text_strong)))
        } else {
            let bands = wrapped
                .bands(&selected, px(NEWLINE_SELECTION_WIDTH))
                .into_iter()
                .map(|b| fill(Bounds::new(origin + b.origin, b.size), p.select_text))
                .collect();
            (bands, None)
        };
        AreaPrepaint {
            wrapped: Rc::new(wrapped),
            origin,
            cursor,
            bands,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        paint_input_and_drag(&self.field, bounds, window, cx);
        let focus_handle = self.field.read(cx).focus_handle.clone();
        let wrapped = prepaint.wrapped.clone();
        let line_height = wrapped.line_height;
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            for band in prepaint.bands.drain(..) {
                window.paint_quad(band);
            }
            let mut top = prepaint.origin.y;
            for line in &wrapped.lines {
                let _ = line.paint(
                    point(prepaint.origin.x, top),
                    line_height,
                    gpui::TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                top += line_height * (line.wrap_boundaries().len() + 1) as f32;
            }
            if focus_handle.is_focused(window)
                && let Some(cursor) = prepaint.cursor.take()
            {
                window.paint_quad(cursor);
            }
        });
        self.field.update(cx, |field, _| {
            field.caret_seen = Some((field.cursor_offset(), field.content.len()));
            field.wrapped = Some(wrapped);
            field.last_bounds = Some(bounds);
        });
    }
}
