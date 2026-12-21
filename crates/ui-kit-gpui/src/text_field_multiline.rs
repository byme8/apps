use std::rc::Rc;

use gpui::{
    App, Context, EntityInputHandler, KeyBinding, Pixels, Point, ScrollEvent, Window, actions,
    point, px,
};

use crate::text_field::{KEY_CONTEXT, TextField};
use crate::text_field_rows::{Wrapped, line_end, line_start};

pub const MULTILINE_CONTEXT: &str = "UiKitTextField multiline";
pub const SUBMITTING_CONTEXT: &str = "UiKitTextField multiline submitting";

actions!(
    ui_kit_text_field,
    [LineUp, LineDown, SelectLineUp, SelectLineDown, InsertLine]
);

pub(crate) fn bind_keys(cx: &mut App) {
    let submitting = format!("{KEY_CONTEXT} && submitting");
    let ctx = format!("{KEY_CONTEXT} && multiline");
    let ctx = Some(ctx.as_str());
    cx.bind_keys([
        KeyBinding::new("up", LineUp, ctx),
        KeyBinding::new("down", LineDown, ctx),
        KeyBinding::new("shift-up", SelectLineUp, ctx),
        KeyBinding::new("shift-down", SelectLineDown, ctx),
        KeyBinding::new("shift-enter", InsertLine, Some(submitting.as_str())),
    ]);
}

impl TextField {
    pub fn multiline(mut self, min_lines: usize, max_lines: usize) -> Self {
        let min = min_lines.max(1);
        self.multiline = Some((min, max_lines.max(min)));
        self
    }

    pub fn submit_on_enter(mut self) -> Self {
        self.submit_on_enter = true;
        self
    }

    pub fn is_multiline(&self) -> bool {
        self.multiline.is_some()
    }

    pub(crate) fn insert_line(
        &mut self,
        _: &InsertLine,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace_text_in_range(None, "\n", window, cx);
    }

    pub(crate) fn home_of(&self, offset: usize) -> usize {
        if self.multiline.is_some() {
            line_start(&self.content, offset)
        } else {
            0
        }
    }

    pub(crate) fn end_of(&self, offset: usize) -> usize {
        if self.multiline.is_some() {
            line_end(&self.content, offset)
        } else {
            self.content.len()
        }
    }

    pub(crate) fn current_wrap(&self, window: &Window) -> Option<Rc<Wrapped>> {
        let wrapped = self.wrapped.as_ref()?;
        if wrapped.text == self.content || self.content.is_empty() {
            return Some(wrapped.clone());
        }
        Some(Rc::new(
            wrapped.reshape(window.text_system(), self.content.clone()),
        ))
    }

    pub(crate) fn area_index(&self, position: Point<Pixels>) -> usize {
        let (Some(bounds), Some(wrapped)) = (self.last_bounds.as_ref(), self.wrapped.as_ref())
        else {
            return 0;
        };
        if self.content.is_empty() {
            return 0;
        }
        if wrapped.text != self.content {
            return self.content.len();
        }
        let local = point(
            position.x - bounds.left(),
            position.y - bounds.top() + self.scroll_y.y(),
        );
        wrapped.index_at(local).min(self.content.len())
    }

    pub(crate) fn area_caret_bottom(&self) -> Option<Point<Pixels>> {
        let bounds = self.last_bounds.as_ref()?;
        let wrapped = self.wrapped.as_ref()?;
        let caret = if self.content.is_empty() {
            point(px(0.0), px(0.0))
        } else {
            wrapped.caret(self.cursor_offset())
        };
        Some(point(
            bounds.left() + caret.x,
            bounds.top() + caret.y - self.scroll_y.y() + wrapped.line_height,
        ))
    }

    fn vertical_target(&self, delta: isize, window: &Window) -> Option<(usize, Pixels)> {
        let wrapped = self.current_wrap(window)?;
        if self.content.is_empty() {
            return Some((0, px(0.0)));
        }
        let cursor = self.cursor_offset();
        let goal = self.goal_x.unwrap_or_else(|| wrapped.caret(cursor).x);
        let edge = if delta < 0 { 0 } else { self.content.len() };
        let to = wrapped.vertical(cursor, delta, goal).unwrap_or(edge);
        Some((to.min(self.content.len()), goal))
    }

    fn step_line(
        &mut self,
        delta: isize,
        select: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((to, goal)) = self.vertical_target(delta, window) else {
            return;
        };
        if select {
            self.select_to(to, window, cx);
        } else {
            self.move_to(to, window, cx);
        }
        self.goal_x = Some(goal);
    }

    pub(crate) fn line_up(&mut self, _: &LineUp, window: &mut Window, cx: &mut Context<Self>) {
        self.step_line(-1, false, window, cx);
    }

    pub(crate) fn line_down(&mut self, _: &LineDown, window: &mut Window, cx: &mut Context<Self>) {
        self.step_line(1, false, window, cx);
    }

    pub(crate) fn select_line_up(
        &mut self,
        _: &SelectLineUp,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.step_line(-1, true, window, cx);
    }

    pub(crate) fn select_line_down(
        &mut self,
        _: &SelectLineDown,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.step_line(1, true, window, cx);
    }

    pub(crate) fn on_wheel(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (y, max) = (self.scroll_y.y(), self.scroll_y.max());
        if max <= px(0.0) {
            return;
        }
        let line_height = self
            .wrapped
            .as_ref()
            .map_or(window.line_height(), |w| w.line_height);
        let dy = event.delta.pixel_delta(line_height).y;
        let next = (y - dy).clamp(px(0.0), max);
        if next != y {
            self.scroll_y.set(next, max);
            cx.stop_propagation();
            cx.notify();
        }
    }
}
