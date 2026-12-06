use gpui::{
    App, Bounds, ContentMask, Element, ElementId, ElementInputHandler, Entity, GlobalElementId,
    LayoutId, Pixels, SharedString, Style, TextAlign, Window, point, px, relative, size,
};
use ui_kit_gpui::diff_view::mono_family;
use ui_kit_gpui::theme::{space, text};

use crate::grid;
use crate::paint::{Painted, paint_frame};
use crate::pty::Size;
use crate::terminal::{Layout, Terminal};

pub const LINE_HEIGHT: f32 = 18.0;
const MIN_COLS: usize = 2;

pub(crate) struct TerminalElement {
    pub terminal: Entity<Terminal>,
}

fn measure(window: &mut Window, family: &SharedString, bounds: Bounds<Pixels>) -> Layout {
    let font = window
        .text_system()
        .resolve_font(&gpui::font(family.clone()));
    let size = px(text::MONOSPACE);
    let cell_width = window
        .text_system()
        .advance(font, size, 'm')
        .map_or(size * 0.6, |a| a.width);
    let cell_height = px(LINE_HEIGHT);
    let pad = px(space::ITEM_X);
    let width = (bounds.size.width - pad * 2.0).max(Pixels::ZERO);
    let height = (bounds.size.height - pad * 2.0).max(Pixels::ZERO);
    Layout {
        origin: bounds.origin + point(pad, pad),
        cell_width,
        cell_height,
        cols: ((width / cell_width).floor() as usize).max(MIN_COLS),
        rows: ((height / cell_height).floor() as usize).max(1),
    }
}

impl Element for TerminalElement {
    type RequestLayoutState = ();
    type PrepaintState = Painted;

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
        style.size.height = relative(1.).into();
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
        let family = mono_family(cx);
        let layout = measure(window, &family, bounds);
        let (frame, focused, marked) = self.terminal.update(cx, |t, _| {
            t.resize(Size {
                cols: layout.cols,
                rows: layout.rows,
                cell_width: f32::from(layout.cell_width),
                cell_height: f32::from(layout.cell_height),
            });
            t.layout = Some(layout);
            let frame = grid::frame(&t.term.lock(), layout.rows);
            t.cursor_bounds = frame.cursor.as_ref().map(|c| {
                let origin = layout.origin
                    + point(
                        layout.cell_width * c.col as f32,
                        layout.cell_height * c.row as f32,
                    );
                Bounds::new(origin, size(layout.cell_width, layout.cell_height))
            });
            (frame, t.focus.is_focused(window), t.marked.clone())
        });
        paint_frame(&frame, &layout, focused, marked.as_deref(), &family, window)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        painted: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus = self.terminal.read(cx).focus.clone();
        window.handle_input(
            &focus,
            ElementInputHandler::new(bounds, self.terminal.clone()),
            cx,
        );
        let line_height = px(LINE_HEIGHT);
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            for quad in painted.fills.drain(..) {
                window.paint_quad(quad);
            }
            for (origin, line) in &painted.lines {
                let _ = line.paint(*origin, line_height, TextAlign::Left, None, window, cx);
            }
            for quad in painted.cursor.drain(..) {
                window.paint_quad(quad);
            }
            if let Some((origin, line)) = &painted.cursor_text {
                let _ = line.paint(*origin, line_height, TextAlign::Left, None, window, cx);
            }
        });
    }
}
