use gpui::{
    App, Bounds, Context, Div, Pixels, Point, SharedString, Window, div, point, prelude::*, px,
};

use crate::elevation;
use crate::menu;
use crate::tabs::{TAB_GAP, TAB_HEIGHT, TAB_MAX_WIDTH, TAB_PAD_LEFT};
use crate::theme::{self, palette, radius, text};

pub const DROP_FRAME: f32 = 2.0;
pub const BESIDE_POINTER: f32 = 12.0;
pub const EDGE_ZONE: f32 = 32.0;
pub const EDGE_SPEED: f32 = 600.0;
const LONGEST_STEP: f64 = 0.1;

pub struct DragPreview {
    title: SharedString,
    detail: Option<SharedString>,
    offset: Point<Pixels>,
}

impl DragPreview {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            detail: None,
            offset: Point::default(),
        }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn beside(mut self, offset: Point<Pixels>) -> Self {
        self.offset = offset + point(px(BESIDE_POINTER), px(BESIDE_POINTER));
        self
    }
}

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        let detail = self.detail.clone().map(|detail| {
            div()
                .flex_none()
                .font_weight(gpui::FontWeight::NORMAL)
                .text_color(p.text_dim)
                .child(detail)
        });
        let shown = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(TAB_GAP))
            .h(px(TAB_HEIGHT))
            .max_w(px(TAB_MAX_WIDTH))
            .px(px(TAB_PAD_LEFT))
            .rounded(px(radius::ROW))
            .bg(p.popover)
            .border_1()
            .border_color(menu::edge())
            .shadow(elevation::menu())
            .font_family(theme::fonts(cx).body.clone())
            .font_weight(theme::MEDIUM)
            .text_size(px(text::SMALL))
            .line_height(px(text::LINE_SMALL))
            .text_color(p.text_strong)
            .whitespace_nowrap()
            .child(div().min_w_0().truncate().child(self.title.clone()))
            .children(detail);
        div()
            .flex()
            .items_start()
            .pl(self.offset.x)
            .pt(self.offset.y)
            .child(shown)
    }
}

pub fn drop_into<T: 'static>(
    target: Div,
    corner: f32,
    on_drop: impl Fn(&T, &mut Window, &mut App) + 'static,
) -> Div {
    let accent = palette().accent;
    let frame = div()
        .id("drop-frame")
        .absolute()
        .inset_0()
        .rounded(px(corner))
        .drag_over::<T>(move |s, _, _, _| s.border(px(DROP_FRAME)).border_color(accent));
    target.relative().on_drop(on_drop).child(frame)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropSide {
    Above,
    Below,
}

pub fn drop_beside<T: 'static>(
    target: Div,
    side: DropSide,
    on_drop: impl Fn(&T, &mut Window, &mut App) + 'static,
) -> Div {
    let accent = palette().accent;
    let bar = div()
        .id("drop-bar")
        .absolute()
        .inset_0()
        .drag_over::<T>(move |s, _, _, _| {
            let s = s.border_color(accent);
            match side {
                DropSide::Above => s.border_t(px(DROP_FRAME)),
                DropSide::Below => s.border_b(px(DROP_FRAME)),
            }
        });
    target.relative().on_drop(on_drop).child(bar)
}

#[derive(Default)]
pub struct EdgeScroll {
    last: Option<f64>,
}

fn depth(pointer: Point<Pixels>, view: Bounds<Pixels>) -> Option<f32> {
    if pointer.x < view.left() || pointer.x > view.right() {
        return None;
    }
    let above = EDGE_ZONE - f32::from(pointer.y - view.top());
    let below = EDGE_ZONE - f32::from(view.bottom() - pointer.y);
    let deepest = above.max(below).min(EDGE_ZONE);
    let toward = if above > below { -1.0 } else { 1.0 };
    (deepest > 0.0).then_some(deepest * toward)
}

impl EdgeScroll {
    pub fn step(&mut self, pointer: Point<Pixels>, view: Bounds<Pixels>, now: f64) -> Option<f32> {
        let Some(depth) = depth(pointer, view) else {
            self.last = None;
            return None;
        };
        let since = self.last.map_or(0.0, |last| now - last);
        self.last = Some(now);
        let time = since.clamp(0.0, LONGEST_STEP) as f32;
        Some(EDGE_SPEED * depth / EDGE_ZONE * time)
    }
}
