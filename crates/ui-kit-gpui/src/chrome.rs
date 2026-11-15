use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, BorderStyle, Bounds, Div, IntoElement, MouseButton, PathBuilder, Pixels, Point,
    Rgba, Window, WindowControlArea, canvas, div, point, prelude::*, px, quad, size,
};

use crate::inspect::{Inspect, InspectExt};
use crate::theme::{self, palette, space, stroke};
use crate::widgets::{labelled, tip};

pub const TITLE_HEIGHT: f32 = 42.0;
pub const TITLE_INSET: f32 = 14.0;
pub const WINDOW_BUTTON_WIDTH: f32 = 46.0;
pub const WINDOW_OUTLINE: f32 = 0.6;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub const GRIP: f32 = 5.0;

const MAC: bool = cfg!(target_os = "macos");
const MAC_TRAFFIC_LIGHTS: f32 = 78.0;

#[derive(Clone, Default)]
pub struct TitleBarState {
    should_move: Rc<Cell<bool>>,
}

pub fn title_content() -> Div {
    let inset = if MAC { MAC_TRAFFIC_LIGHTS } else { TITLE_INSET };
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(space::CONTROL_HEIGHT))
        .ml(px(inset))
        .mr(px(TITLE_INSET))
}

pub fn title_bar(content: impl IntoElement, state: &TitleBarState, window: &Window) -> Inspect {
    let maximized = window.is_maximized();
    let bar = div()
        .id("title-bar")
        .flex()
        .flex_none()
        .items_center()
        .h(px(TITLE_HEIGHT))
        .bg(palette().panel)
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
        .child(content);
    let bar = if MAC {
        bar
    } else {
        bar.child(
            div()
                .flex()
                .flex_none()
                .h_full()
                .child(window_button(Control::Minimize, maximized))
                .child(window_button(Control::Maximize, maximized))
                .child(window_button(Control::Close, maximized))
                .inspect_as("window buttons"),
        )
    };
    bar.inspect_as("title bar")
}

#[derive(Clone, Copy, PartialEq)]
enum Control {
    Minimize,
    Maximize,
    Close,
}

fn window_button(control: Control, maximized: bool) -> impl IntoElement {
    let p = palette();
    let (id, name, area) = match control {
        Control::Minimize => ("window-minimize", "Minimize", WindowControlArea::Min),
        Control::Maximize if maximized => ("window-maximize", "Restore", WindowControlArea::Max),
        Control::Maximize => ("window-maximize", "Maximize", WindowControlArea::Max),
        Control::Close => ("window-close", "Close", WindowControlArea::Close),
    };
    let hover_fill = if control == Control::Close {
        p.danger
    } else {
        p.raised_hover
    };
    let button = div()
        .id(id)
        .flex_none()
        .w(px(WINDOW_BUTTON_WIDTH))
        .h_full()
        .occlude()
        .hover(move |st| st.bg(hover_fill))
        .window_control_area(area)
        .tooltip(tip(name))
        .when(!cfg!(windows), |d| {
            d.on_click(move |_, window, _| match control {
                Control::Minimize => window.minimize_window(),
                Control::Maximize => window.zoom_window(),
                Control::Close => window.remove_window(),
            })
        })
        .child(
            canvas(|_, _, _| (), move |bounds, (), window, _| {
                let p = palette();
                let hovered = bounds.contains(&window.mouse_position());
                let ink = match (hovered, control) {
                    (false, _) => p.text_dim,
                    (true, Control::Close) => p.canvas,
                    (true, _) => p.text_strong,
                };
                paint_glyph(window, bounds.center(), control, maximized, ink);
            })
            .size_full(),
        );
    labelled(button, name)
}

fn paint_glyph(window: &mut Window, c: Point<Pixels>, control: Control, maximized: bool, ink: Rgba) {
    let panel = palette().panel;
    let stroke = |window: &mut Window, points: &[(f32, f32)]| {
        let mut path = PathBuilder::stroke(px(stroke::ICON));
        for (i, &(x, y)) in points.iter().enumerate() {
            let at = point(c.x + px(x), c.y + px(y));
            if i == 0 {
                path.move_to(at);
            } else {
                path.line_to(at);
            }
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, ink);
        }
    };
    let square = |window: &mut Window, dx: f32, dy: f32, side: f32, fill: Rgba| {
        let bounds = Bounds::new(
            point(c.x + px(dx - side / 2.0), c.y + px(dy - side / 2.0)),
            size(px(side), px(side)),
        );
        window.paint_quad(quad(bounds, px(1.0), fill, px(stroke::ICON), ink, BorderStyle::default()));
    };
    match control {
        Control::Minimize => stroke(window, &[(-5.0, 0.0), (5.0, 0.0)]),
        Control::Maximize if maximized => {
            square(window, 1.5, -1.5, 8.0, theme::tint(panel, 0.0));
            square(window, -1.0, 1.0, 8.0, panel);
        }
        Control::Maximize => square(window, 0.0, 0.0, 10.0, theme::tint(panel, 0.0)),
        Control::Close => {
            stroke(window, &[(-5.0, -5.0), (5.0, 5.0)]);
            stroke(window, &[(-5.0, 5.0), (5.0, -5.0)]);
        }
    }
}

pub fn window_edges(window: &Window) -> AnyElement {
    if window.is_maximized() {
        return div().into_any_element();
    }
    let outline = div()
        .absolute()
        .inset_0()
        .border_1()
        .border_color(theme::tint(palette().line_strong, WINDOW_OUTLINE));
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    let outline = if matches!(window.window_decorations(), gpui::Decorations::Client { .. }) {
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
