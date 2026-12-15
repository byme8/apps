use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Div, ElementId, IntoElement, MouseButton, Pixels, Point, Rgba,
    SharedString, Size, Stateful, TitlebarOptions, Window, WindowBounds, WindowControlArea,
    WindowDecorations, WindowOptions, div, point, prelude::*, px,
};

use crate::chrome_buttons;
pub use crate::chrome_buttons::WINDOW_BUTTON_WIDTH;
use crate::icons;
use crate::inspect::{Inspect, InspectExt};
use crate::theme::{self, palette, space, text};

pub const TITLE_HEIGHT: f32 = 36.0;
pub const TITLE_INSET: f32 = space::EDGE;
pub const BREADCRUMB_SEPARATOR: &str = "\u{203A}";
pub const BREADCRUMB_GIVE_WAY: f32 = 1000.0;
pub const STATUS_PAD_Y: f32 = 3.0;
pub const STATUS_GAP: f32 = 18.0;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub const GRIP: f32 = 5.0;

const MAC: bool = cfg!(target_os = "macos");
const MAC_TRAFFIC_LIGHTS: f32 = 86.0;

#[derive(Clone, Default)]
pub struct TitleBarState {
    should_move: Rc<Cell<bool>>,
}

const MAC_LIGHT_HEIGHT: f32 = 14.0;

pub fn traffic_light_position() -> Option<Point<Pixels>> {
    MAC.then(|| point(px(TITLE_INSET), px((TITLE_HEIGHT - MAC_LIGHT_HEIGHT) / 2.0)))
}

pub fn window_options(
    title: impl Into<SharedString>,
    bounds: Bounds<Pixels>,
    min_size: Size<Pixels>,
) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: true,
            traffic_light_position: traffic_light_position(),
        }),
        window_decorations: Some(WindowDecorations::Client),
        app_owns_titlebar_drag: true,
        window_min_size: Some(min_size),
        ..Default::default()
    }
}

pub fn leading_inset() -> f32 {
    if MAC { MAC_TRAFFIC_LIGHTS } else { TITLE_INSET }
}

pub fn has_traffic_lights() -> bool {
    MAC
}

pub fn leading_inset_from(left: f32) -> f32 {
    (leading_inset() - left).max(TITLE_INSET)
}

pub fn title_content() -> Div {
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(space::CONTROL_HEIGHT))
        .ml(px(leading_inset()))
        .mr(px(TITLE_INSET))
}

pub fn drag_region(id: impl Into<ElementId>, state: &TitleBarState) -> Stateful<Div> {
    div()
        .id(id)
        .window_control_area(WindowControlArea::Drag)
        .when(!cfg!(windows), |d| {
            let (down, up, out, moved) = (
                state.should_move.clone(),
                state.should_move.clone(),
                state.should_move.clone(),
                state.should_move.clone(),
            );
            d.on_mouse_down(MouseButton::Left, move |_, _, _| down.set(true))
                .on_mouse_up(MouseButton::Left, move |_, _, _| up.set(false))
                .on_mouse_down_out(move |_, _, _| out.set(false))
                .on_mouse_move(move |_, window, _| {
                    if moved.replace(false) {
                        window.start_window_move();
                    }
                })
                .on_click(|e, window, _| {
                    if e.click_count() == 2 {
                        if MAC {
                            window.titlebar_double_click();
                        } else {
                            window.zoom_window();
                        }
                    }
                })
        })
}

pub fn top_row(id: impl Into<ElementId>, state: &TitleBarState) -> Stateful<Div> {
    drag_region(id, state)
        .flex()
        .flex_none()
        .items_center()
        .h(px(TITLE_HEIGHT))
}

pub fn window_controls(window: &Window, surface: Rgba) -> AnyElement {
    if MAC {
        return div().into_any_element();
    }
    chrome_buttons::cluster(window.is_maximized(), surface).into_any_element()
}

pub fn content_top(
    id: impl Into<ElementId>,
    state: &TitleBarState,
    window: &Window,
    leading_x: f32,
    lead: impl IntoElement,
    actions: impl IntoElement,
) -> Stateful<Div> {
    content_top_floored(id, state, window, leading_x, 0.0, lead, actions)
}

pub fn content_top_floored(
    id: impl Into<ElementId>,
    state: &TitleBarState,
    window: &Window,
    leading_x: f32,
    lead_min: f32,
    lead: impl IntoElement,
    actions: impl IntoElement,
) -> Stateful<Div> {
    top_row(id, state)
        .child(title_slots_floored(leading_x, lead_min, lead, actions))
        .child(window_controls(window, palette().canvas))
}

pub fn title_slots(leading_x: f32, lead: impl IntoElement, actions: impl IntoElement) -> Div {
    title_slots_floored(leading_x, 0.0, lead, actions)
}

pub fn title_slots_floored(
    leading_x: f32,
    lead_min: f32,
    lead: impl IntoElement,
    actions: impl IntoElement,
) -> Div {
    let lead = div()
        .flex()
        .flex_1()
        .min_w(px(lead_min))
        .overflow_hidden()
        .items_center()
        .child(lead);
    let actions = div()
        .flex()
        .min_w_0()
        .overflow_hidden()
        .items_center()
        .gap(px(space::ITEM_X))
        .mx(px(TITLE_INSET))
        .child(actions);
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .items_center()
        .pl(px(leading_inset_from(leading_x)))
        .child(lead)
        .child(actions)
}

pub fn sidebar_cell(width: f32) -> Div {
    let p = palette();
    div()
        .flex()
        .flex_none()
        .h_full()
        .w(px(width))
        .min_w_0()
        .items_center()
        .gap(px(space::ITEM_X))
        .bg(p.panel)
}

pub fn status_bar() -> Div {
    let p = palette();
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap(px(STATUS_GAP))
        .px(px(space::EDGE))
        .py(px(STATUS_PAD_Y))
        .border_t_1()
        .border_color(p.line)
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(p.text_dim)
        .whitespace_nowrap()
}

pub fn title_bar(content: impl IntoElement, state: &TitleBarState, window: &Window) -> Inspect {
    let panel = palette().panel;
    top_row("title-bar", state)
        .bg(panel)
        .child(content)
        .child(window_controls(window, panel))
        .inspect_as("title bar")
}

pub fn app_mark(glyph: char, name: impl Into<SharedString>, cx: &App) -> Div {
    let p = palette();
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::ITEM_X))
        .child(icons::glyph(glyph, text::ICON, p.accent, cx))
        .child(
            div()
                .font_weight(theme::STRONG)
                .text_color(p.text_strong)
                .child(name.into()),
        )
}

pub fn breadcrumb(trail: &[&str]) -> Div {
    let p = palette();
    let last = trail.len().saturating_sub(1);
    let mut row = div()
        .flex()
        .min_w_0()
        .items_center()
        .gap(px(space::ITEM_X))
        .overflow_hidden();
    for (i, part) in trail.iter().enumerate() {
        if i > 0 {
            row = row.child(
                div()
                    .flex_none()
                    .text_color(p.text_dim)
                    .child(BREADCRUMB_SEPARATOR),
            );
        }
        let segment = div().child(SharedString::from(part.to_string()));
        row = row.child(if i < last {
            segment
                .min_w_0()
                .truncate()
                .flex_shrink(BREADCRUMB_GIVE_WAY)
                .text_color(p.text_dim)
        } else if last > 0 {
            segment
                .flex_none()
                .font_weight(theme::STRONG)
                .text_color(p.text_strong)
        } else {
            segment
                .min_w_0()
                .truncate()
                .font_weight(theme::STRONG)
                .text_color(p.text_strong)
        });
    }
    row
}

pub fn window_edges(window: &Window) -> AnyElement {
    if window.is_maximized() {
        return div().into_any_element();
    }
    let outline = div()
        .absolute()
        .inset_0()
        .border_1()
        .border_color(theme::tint(
            palette().line_strong,
            theme::fills().window_outline,
        ));
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    let outline = if matches!(
        window.window_decorations(),
        gpui::Decorations::Client { .. }
    ) {
        outline.children(linux_grips())
    } else {
        outline
    };
    outline.into_any_element()
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn linux_grips() -> Vec<AnyElement> {
    use gpui::ResizeEdge as E;
    let g = px(GRIP);
    let edges = [
        E::Top,
        E::Bottom,
        E::Left,
        E::Right,
        E::TopLeft,
        E::TopRight,
        E::BottomLeft,
        E::BottomRight,
    ];
    edges
        .into_iter()
        .enumerate()
        .map(|(i, edge)| {
            let d = div().id(("resize-grip", i)).absolute().occlude();
            let d = match edge {
                E::Top => d.top_0().left(g).right(g).h(g).cursor_ns_resize(),
                E::Bottom => d.bottom_0().left(g).right(g).h(g).cursor_ns_resize(),
                E::Left => d.left_0().top(g).bottom(g).w(g).cursor_ew_resize(),
                E::Right => d.right_0().top(g).bottom(g).w(g).cursor_ew_resize(),
                E::TopLeft => d.top_0().left_0().size(g).cursor_nwse_resize(),
                E::BottomRight => d.bottom_0().right_0().size(g).cursor_nwse_resize(),
                E::TopRight => d.top_0().right_0().size(g).cursor_nesw_resize(),
                E::BottomLeft => d.bottom_0().left_0().size(g).cursor_nesw_resize(),
            };
            d.on_mouse_down(MouseButton::Left, move |_, window, _| {
                window.start_window_resize(edge)
            })
            .into_any_element()
        })
        .collect()
}
