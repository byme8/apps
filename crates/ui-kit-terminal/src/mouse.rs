use alacritty_terminal::grid::Scroll;
use alacritty_terminal::index::{Column, Point as GridPoint, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::{TermMode, viewport_to_point};
use gpui::{
    Context, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Point, ScrollEvent, Window,
};

use crate::keys;
use crate::terminal::Terminal;

impl Terminal {
    fn grid_point(&self, position: Point<Pixels>) -> Option<(GridPoint, Side)> {
        let layout = self.layout?;
        let local = position - layout.origin;
        let x = (local.x / layout.cell_width).max(0.0);
        let y = (local.y / layout.cell_height).max(0.0);
        let col = (x.floor() as usize).min(layout.cols.saturating_sub(1));
        let row = (y.floor() as usize).min(layout.rows.saturating_sub(1));
        let side = if x.fract() < 0.5 {
            Side::Left
        } else {
            Side::Right
        };
        let offset = self.term.lock().grid().display_offset();
        Some((
            viewport_to_point(offset, GridPoint::new(row, Column(col))),
            side,
        ))
    }

    pub(crate) fn mouse_down(
        &mut self,
        e: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus, cx);
        let Some((point, side)) = self.grid_point(e.position) else {
            return;
        };
        let kind = match e.click_count {
            0 | 1 => SelectionType::Simple,
            2 => SelectionType::Semantic,
            _ => SelectionType::Lines,
        };
        self.term.lock().selection = Some(Selection::new(kind, point, side));
        self.selecting = true;
        cx.notify();
    }

    pub(crate) fn mouse_move(
        &mut self,
        e: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.selecting || e.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let Some((point, side)) = self.grid_point(e.position) else {
            return;
        };
        if let Some(selection) = self.term.lock().selection.as_mut() {
            selection.update(point, side);
        }
        cx.notify();
    }

    pub(crate) fn mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.selecting = false;
        let mut term = self.term.lock();
        if term.selection.as_ref().is_some_and(Selection::is_empty) {
            term.selection = None;
        }
        cx.notify();
    }

    pub(crate) fn scroll_wheel(&mut self, e: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(layout) = self.layout else { return };
        self.scroll_rest += e.delta.pixel_delta(layout.cell_height).y;
        let lines = (self.scroll_rest / layout.cell_height).trunc() as i32;
        if lines == 0 {
            return;
        }
        self.scroll_rest -= layout.cell_height * lines as f32;
        let mode = self.mode();
        if mode.contains(TermMode::ALT_SCREEN | TermMode::ALTERNATE_SCROLL)
            && !mode.intersects(TermMode::MOUSE_MODE)
        {
            let arrow = if lines > 0 { "A" } else { "B" };
            let prefix = if mode.contains(TermMode::APP_CURSOR) {
                "\x1bO"
            } else {
                "\x1b["
            };
            let bytes = format!("{prefix}{arrow}").repeat(lines.unsigned_abs() as usize);
            self.input(bytes.into_bytes(), cx);
            return;
        }
        self.term.lock().scroll_display(Scroll::Delta(lines));
        cx.notify();
    }

    pub(crate) fn key_down(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &e.keystroke;
        let m = &keystroke.modifiers;
        if m.platform {
            return;
        }
        if m.control && !m.shift && !m.alt && keystroke.key == "c" && self.copy(cx) {
            cx.stop_propagation();
            return;
        }
        if let Some(bytes) = keys::escape(keystroke, self.mode()) {
            self.marked = None;
            self.input(bytes, cx);
            cx.stop_propagation();
        }
    }
}
