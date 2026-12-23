use gpui::{
    App, Bounds, ContentMask, DispatchPhase, Element, ElementId, ElementInputHandler, Entity,
    GlobalElementId, LayoutId, MouseMoveEvent, PaintQuad, Pixels, ShapedLine, SharedString, Style,
    TextRun, UnderlineStyle, Window, fill, point, px, relative, size,
};

use crate::text_field::{CARET_WIDTH, TextField};
use crate::theme::palette;

pub(crate) struct TextElement {
    pub field: Entity<TextField>,
}

pub(crate) struct PrepaintState {
    line: ShapedLine,
    scroll: Pixels,
    cursor: Option<PaintQuad>,
    selection: Option<PaintQuad>,
}

pub(crate) fn display_runs(
    field: &TextField,
    window: &Window,
) -> (SharedString, Vec<TextRun>, Pixels) {
    let p = palette();
    let content = field.content.clone();
    let style = window.text_style();
    let (display_text, text_color) = if content.is_empty() {
        (field.placeholder.clone(), p.text_dim.into())
    } else {
        (content.clone(), style.color)
    };
    let run = TextRun {
        len: display_text.len(),
        font: style.font(),
        color: text_color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let runs = match field.marked_range.as_ref() {
        Some(marked) if !content.is_empty() => vec![
            TextRun {
                len: marked.start,
                ..run.clone()
            },
            TextRun {
                len: marked.end - marked.start,
                underline: Some(UnderlineStyle {
                    color: Some(run.color),
                    thickness: px(1.0),
                    wavy: false,
                }),
                ..run.clone()
            },
            TextRun {
                len: display_text.len() - marked.end,
                ..run
            },
        ]
        .into_iter()
        .filter(|run| run.len > 0)
        .collect(),
        _ => vec![run],
    };
    let font_size = style.font_size.to_pixels(window.rem_size());
    (display_text, runs, font_size)
}

pub(crate) fn paint_input_and_drag(
    field: &Entity<TextField>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let (focus_handle, selecting, disabled) = {
        let f = field.read(cx);
        (f.focus_handle.clone(), f.is_selecting, f.disabled)
    };
    if !disabled {
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, field.clone()),
            cx,
        );
    }
    if selecting {
        let field = field.clone();
        window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble {
                field.update(cx, |f, cx| f.drag_to(e.position, window, cx));
            }
        });
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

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
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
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
        let content = field.content.clone();
        let selected_range = field.selected_range.clone();
        let cursor = field.cursor_offset();
        let (display_text, runs, font_size) = display_runs(field, window);
        let line = window
            .text_system()
            .shape_line(display_text, font_size, &runs, None);

        let caret_x = if content.is_empty() {
            px(0.0)
        } else {
            line.x_for_index(cursor)
        };
        let width = bounds.size.width - px(CARET_WIDTH);
        let mut scroll = field.scroll;
        if caret_x - scroll > width {
            scroll = caret_x - width;
        }
        if caret_x < scroll {
            scroll = caret_x;
        }
        let overflow = if content.is_empty() {
            px(0.0)
        } else {
            (line.width - width).max(px(0.0))
        };
        scroll = scroll.clamp(px(0.0), overflow);
        let left = bounds.left() - scroll;

        let (selection, cursor) = if selected_range.is_empty() || content.is_empty() {
            let caret = Bounds::new(
                point(left + caret_x, bounds.top()),
                size(px(CARET_WIDTH), bounds.size.height),
            );
            (None, Some(fill(caret, p.text_strong)))
        } else {
            let band = Bounds::from_corners(
                point(left + line.x_for_index(selected_range.start), bounds.top()),
                point(left + line.x_for_index(selected_range.end), bounds.bottom()),
            );
            (Some(fill(band, p.select_text)), None)
        };
        PrepaintState {
            line,
            scroll,
            cursor,
            selection,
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
        let line = prepaint.line.clone();
        let scroll = prepaint.scroll;
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            if let Some(selection) = prepaint.selection.take() {
                window.paint_quad(selection)
            }
            let _ = line.paint(
                point(bounds.left() - scroll, bounds.top()),
                window.line_height(),
                gpui::TextAlign::Left,
                None,
                window,
                cx,
            );
            if focus_handle.is_focused(window)
                && let Some(cursor) = prepaint.cursor.take()
            {
                window.paint_quad(cursor);
            }
        });
        self.field.update(cx, |field, _| {
            field.last_layout = Some(line);
            field.last_bounds = Some(bounds);
            field.scroll = scroll;
        });
    }
}
