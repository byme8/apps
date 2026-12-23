use gpui::{
    BorderStyle, Bounds, HitboxBehavior, IntoElement, PathBuilder, Pixels, Point, Rgba, Window,
    WindowControlArea, canvas, div, point, prelude::*, px, quad, size,
};

use crate::chrome::TITLE_HEIGHT;
use crate::inspect::{Inspect, InspectExt};
use crate::theme::{self, palette, stroke};
use crate::widgets::{labelled, tip};

pub const WINDOW_BUTTON_WIDTH: f32 = 46.0;

#[derive(Clone, Copy, PartialEq)]
enum Control {
    Minimize,
    Maximize,
    Close,
}

pub(crate) fn cluster(maximized: bool, surface: Rgba) -> Inspect {
    div()
        .flex()
        .flex_none()
        .self_start()
        .h_full()
        .max_h(px(TITLE_HEIGHT))
        .child(window_button(Control::Minimize, maximized, surface))
        .child(window_button(Control::Maximize, maximized, surface))
        .child(window_button(Control::Close, maximized, surface))
        .inspect_as("window buttons")
}

fn window_button(control: Control, maximized: bool, surface: Rgba) -> impl IntoElement {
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
        .hoverable_tooltip(tip(name))
        .when(!cfg!(windows), |d| {
            d.on_click(move |_, window, _| match control {
                Control::Minimize => window.minimize_window(),
                Control::Maximize => window.zoom_window(),
                Control::Close => window.remove_window(),
            })
        })
        .child(
            canvas(
                |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                move |bounds, hitbox, window, _| {
                    let p = palette();
                    let hovered = hitbox.is_hovered(window);
                    let ink = match (hovered, control) {
                        (false, _) => p.text_dim,
                        (true, Control::Close) => p.on_fill,
                        (true, _) => p.text_strong,
                    };
                    let under = if hovered { hover_fill } else { surface };
                    paint_glyph(window, bounds.center(), control, maximized, ink, under);
                },
            )
            .size_full(),
        );
    labelled(button, name)
}

fn paint_glyph(
    window: &mut Window,
    c: Point<Pixels>,
    control: Control,
    maximized: bool,
    ink: Rgba,
    under: Rgba,
) {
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
        window.paint_quad(quad(
            bounds,
            px(1.0),
            fill,
            px(stroke::ICON),
            ink,
            BorderStyle::default(),
        ));
    };
    match control {
        Control::Minimize => stroke(window, &[(-5.0, 0.0), (5.0, 0.0)]),
        Control::Maximize if maximized => {
            square(window, 1.5, -1.5, 8.0, theme::tint(under, 0.0));
            square(window, -1.0, 1.0, 8.0, under);
        }
        Control::Maximize => square(window, 0.0, 0.0, 10.0, theme::tint(under, 0.0)),
        Control::Close => {
            stroke(window, &[(-5.0, -5.0), (5.0, 5.0)]);
            stroke(window, &[(-5.0, 5.0), (5.0, -5.0)]);
        }
    }
}
