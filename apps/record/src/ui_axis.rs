use gpui::{
    AnyElement, Bounds, Context, MouseButton, MouseDownEvent, Role, canvas, div, fill, point,
    prelude::*, px, size,
};
use ui_kit_gpui::inspect::InspectExt;

use crate::app::App;
use crate::theme::{self, text};
use crate::ui_gesture::Gesture;
use crate::ui_nav::{BAR, RULER, thumb, wave_width};
use crate::ui_wave::HEADER;

const THUMB_INSET: f32 = 3.0;
const THUMB_RADIUS: f32 = 4.0;
const TICK: f32 = 6.0;
const LABEL_CHAR: f32 = 6.8;
const STEPS: [f64; 14] = [
    0.01, 0.05, 0.1, 0.5, 1.0, 2.0, 5.0, 10.0, 30.0, 60.0, 120.0, 300.0, 600.0, 1800.0,
];
const MIN_TICK_GAP: f64 = 90.0;

fn spacer() -> gpui::Div {
    div().flex_none().w(px(HEADER)).h_full()
}

pub fn ruler(app: &App, cx: &mut Context<App>) -> AnyElement {
    let (start, per_px) = (app.view.start, app.view.per_px);
    let width = wave_width(app, 0.0);
    let step = STEPS
        .into_iter()
        .find(|s| s / per_px >= MIN_TICK_GAP)
        .unwrap_or(3600.0);
    let end = start + width * per_px;
    let mut ticks = Vec::new();
    let mut s = (start / step).ceil() * step;
    while s <= end {
        ticks.push(s);
        s += step;
    }
    let mut labels = Vec::new();
    for &s in &ticks {
        let x = ((s - start) / per_px) as f32;
        let label = if step < 1.0 {
            format!("{s:.2}")
        } else {
            theme::clock(s).trim_end_matches(".00").to_string()
        };
        if x + 3.0 + label.len() as f32 * LABEL_CHAR <= width as f32 {
            labels.push(
                theme::label(label, text::SMALL, theme::palette().text_dim)
                    .absolute()
                    .left(px(x + 3.0))
                    .top(px(2.0))
                    .whitespace_nowrap()
                    .line_height(px(text::SMALL + 2.0)),
            );
        }
    }
    let marks = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            for s in ticks {
                let x = bounds.origin.x + px(((s - start) / per_px) as f32);
                let tick = Bounds::new(
                    point(x, bounds.bottom() - px(TICK)),
                    size(px(1.0), px(TICK)),
                );
                window.paint_quad(fill(tick, theme::palette().line_strong));
            }
        },
    )
    .absolute()
    .size_full();
    let grabbing = matches!(
        app.ui.gesture,
        Some(Gesture::Ruler { dragging: true, .. }) | Some(Gesture::Pan { .. })
    );
    let axis = div()
        .id("ruler")
        .role(Role::Slider)
        .aria_label("Timeline ruler")
        .relative()
        .flex_1()
        .h_full()
        .overflow_hidden()
        .map(|d| {
            if grabbing {
                d.cursor_grabbing()
            } else {
                d.cursor_grab()
            }
        })
        .child(marks)
        .children(labels)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|app, e: &MouseDownEvent, _, cx| {
                let x = f32::from(e.position.x);
                app.ui.gesture = Some(Gesture::Ruler {
                    press: x,
                    last: x,
                    dragging: false,
                });
                cx.notify();
            }),
        );
    div()
        .flex()
        .flex_none()
        .h(px(RULER))
        .border_b_1()
        .border_color(theme::palette().line)
        .child(spacer())
        .child(axis)
        .inspect_as("ruler")
        .into_any_element()
}

pub fn scrollbar(app: &App, cx: &mut Context<App>) -> AnyElement {
    let t = thumb(app);
    let active = matches!(app.ui.gesture, Some(Gesture::Bar { .. }));
    let pal = theme::palette();
    let fill_color = if active {
        pal.line_strong
    } else {
        pal.raised_hover
    };
    let thumb = div()
        .absolute()
        .left(px(t.x))
        .w(px(t.width))
        .top(px(THUMB_INSET))
        .bottom(px(THUMB_INSET))
        .rounded(px(THUMB_RADIUS))
        .bg(fill_color)
        .group_hover("hbar", move |s| s.bg(pal.line_strong));
    let track = div()
        .id("hbar")
        .role(Role::ScrollBar)
        .aria_label("Scroll the timeline")
        .group("hbar")
        .relative()
        .flex_1()
        .h_full()
        .bg(pal.panel)
        .child(thumb)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|app, e: &MouseDownEvent, _, cx| {
                let x = f32::from(e.position.x);
                app.ui.gesture = Some(Gesture::Bar {
                    press: x,
                    last: x,
                    dragging: false,
                });
                cx.notify();
            }),
        );
    div()
        .flex()
        .flex_none()
        .h(px(BAR))
        .child(spacer())
        .child(track)
        .inspect_as("scrollbar")
        .into_any_element()
}

pub fn guide(app: &App) -> Option<AnyElement> {
    let g = app.snap_guide?;
    let x = ((g - app.view.start) / app.view.per_px) as f32;
    if x < 0.0 || x as f64 > wave_width(app, 0.0) {
        return None;
    }
    let line = div()
        .absolute()
        .top_0()
        .bottom(px(BAR))
        .left(px(HEADER + x))
        .w(px(1.0))
        .bg(theme::palette().accent);
    Some(line.into_any_element())
}
