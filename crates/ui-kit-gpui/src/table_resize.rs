use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, ClickEvent, Context, CursorStyle, Div, ElementId, Empty, FontWeight, MouseButton,
    MouseDownEvent, Pixels, SharedString, Stateful, TextRun, Window, div, font, prelude::*, px,
};

use crate::table::{ARROW_GAP, CELL_PAD_X};
use crate::theme::{self, layout, text};

pub const RESIZE_ZONE: f32 = 10.0;
const SORT_ARROW: &str = "↓";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColumnResize {
    pub column: usize,
}

struct NoGhost;

impl Render for NoGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResizeStart {
    pub x: Pixels,
    pub width: f32,
}

pub fn resize_grip(
    id: impl Into<ElementId>,
    column: usize,
    on_start: impl Fn(Pixels, &mut App) + 'static,
    on_fit: impl Fn(&mut Window, &mut App) + 'static,
    on_end: impl Fn(&mut App) + 'static,
) -> Stateful<Div> {
    let on_end = Rc::new(on_end);
    let pressed = Rc::new(Cell::new(None::<Pixels>));
    let press = pressed.clone();
    div()
        .id(id)
        .absolute()
        .top_0()
        .h_full()
        .left(px(-RESIZE_ZONE / 2.0))
        .w(px(RESIZE_ZONE))
        .occlude()
        .cursor(CursorStyle::ResizeColumn)
        .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, _, _| {
            press.set(Some(e.position.x));
        })
        .on_drag(ColumnResize { column }, move |_, _, window, cx| {
            on_start(pressed.take().unwrap_or(window.mouse_position().x), cx);
            let ghost = cx.new(|_| NoGhost);
            let end = on_end.clone();
            cx.observe_release(&ghost, move |_, cx| end(cx)).detach();
            ghost
        })
        .on_click(move |e: &ClickEvent, window, cx| {
            cx.stop_propagation();
            if e.click_count() == 2 {
                on_fit(window, cx);
            }
        })
}

pub fn dragged_width(
    start: ResizeStart,
    x: Pixels,
    min: f32,
    max: f32,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    if cx.active_drag_cursor_style() != Some(CursorStyle::ResizeColumn) {
        cx.set_active_drag_cursor_style(CursorStyle::ResizeColumn, window);
    }
    (start.width - f32::from(x - start.x))
        .round()
        .clamp(min, max.max(min))
}

fn text_width(window: &mut Window, cx: &App, text: &str, size: f32, weight: FontWeight) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let mut f = font(theme::fonts(cx).body.clone());
    f.weight = weight;
    let run = TextRun {
        len: text.len(),
        font: f,
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        px(size),
        &[run],
        None,
    );
    f32::from(line.width).ceil()
}

pub fn min_width(window: &mut Window, cx: &App, label: &str, unit_slot: Option<f32>) -> f32 {
    let label = text_width(window, cx, label, text::BODY, theme::STRONG);
    let arrow = ARROW_GAP + text_width(window, cx, SORT_ARROW, text::BODY, theme::REGULAR);
    (label + arrow).max(unit_slot.unwrap_or(layout::UNIT_SLOT)) + 2.0 * CELL_PAD_X
}

pub fn fit_width<'a>(
    window: &mut Window,
    cx: &App,
    label: &str,
    unit_slot: Option<f32>,
    total: &str,
    numbers: impl IntoIterator<Item = &'a str>,
) -> f32 {
    let slot = unit_slot.unwrap_or(layout::UNIT_SLOT);
    let (total_number, _) = theme::split_size(total);
    let mut widest = text_width(window, cx, total_number, text::SMALL, theme::REGULAR);
    for number in numbers {
        widest = widest.max(text_width(
            window,
            cx,
            number,
            text::ROW_NUMBER,
            theme::REGULAR,
        ));
    }
    (widest + slot + 2.0 * CELL_PAD_X).max(min_width(window, cx, label, unit_slot))
}
