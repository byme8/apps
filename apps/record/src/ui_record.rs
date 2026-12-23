use gpui::{AnyElement, Bounds, Context, Div, canvas, div, fill, point, prelude::*, px, size};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::ease;
use ui_kit_gpui::theme::radius;

use crate::app::App;
use crate::theme::{self, text};
use crate::ui_mic::{mic_state, recording_device};

const LANES_OUT: f64 = 0.12;
const LIVE_IN: f64 = 0.20;
const LANES_BACK: f64 = 0.24;
const TAKE_BLEND: f64 = 0.40;
const RISE: f32 = 8.0;
const INSET: f32 = 18.0;
const CLOCK_SIZE: f32 = 64.0;
const CLOCK_LINE: f32 = 76.0;

#[derive(Clone, Copy)]
pub struct Phase {
    pub lanes: f32,
    pub live: f32,
    pub take: f32,
    pub moving: bool,
}

pub fn phase(recording: bool, elapsed: f64) -> Phase {
    if recording {
        Phase {
            lanes: 1.0 - ease(elapsed, LANES_OUT),
            live: ease(elapsed - LANES_OUT, LIVE_IN),
            take: 1.0,
            moving: elapsed < LANES_OUT + LIVE_IN,
        }
    } else {
        Phase {
            lanes: ease(elapsed, LANES_BACK),
            live: 0.0,
            take: ease(elapsed - LANES_BACK, TAKE_BLEND),
            moving: elapsed < LANES_BACK + TAKE_BLEND,
        }
    }
}

pub fn live(app: &App) -> AnyElement {
    let Some(rec) = &app.recording else {
        return div().into_any_element();
    };
    let shown = app.phase.live;
    let source = recording_device(app).unwrap_or_else(|| "Waiting for a microphone".into());
    let feed = rec.live.clone();
    let wave = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let pal = theme::palette();
            window.paint_quad(fill(bounds, pal.raised).corner_radii(px(radius::ROW)));
            let peaks = feed.peaks.lock().unwrap();
            let width = f32::from(bounds.size.width).max(0.0) as usize;
            let shown = &peaks[peaks.len().saturating_sub(width)..];
            let left = f32::from(bounds.origin.x);
            let mid = f32::from(bounds.center().y);
            let half = f32::from(bounds.size.height) / 2.0 - 4.0;
            for (i, (lo, hi)) in shown.iter().enumerate() {
                let top = mid - hi * half;
                let bottom = mid - lo * half + 1.0;
                let column = Bounds::new(
                    point(px(left + i as f32), px(top)),
                    size(px(1.0), px((bottom - top).max(1.0))),
                );
                window.paint_quad(fill(column, pal.danger));
            }
        },
    )
    .flex_1()
    .w_full();
    div()
        .absolute()
        .inset_0()
        .p(px(INSET))
        .top(px((1.0 - shown) * RISE))
        .opacity(shown)
        .flex()
        .flex_col()
        .child(theme::strong(
            "Recording",
            text::HEADING,
            theme::palette().danger_text,
        ))
        .child(theme::dim(source))
        .child(
            theme::strong(
                theme::clock(rec.live.seconds()),
                CLOCK_SIZE,
                theme::palette().text_strong,
            )
            .mt(px(8.0))
            .line_height(px(CLOCK_LINE)),
        )
        .child(
            div()
                .mt(px(12.0))
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .child(wave),
        )
        .inspect_as("recording view")
        .into_any_element()
}

pub fn side(app: &mut App, _: &mut Context<App>) -> Div {
    let active = recording_device(app);
    let mut mics = div().flex().flex_col();
    for (i, mic) in app
        .settings
        .priority
        .iter()
        .filter(|m| m.enabled)
        .enumerate()
    {
        let (color, state) = mic_state(app, mic);
        let in_use = active.as_deref() == Some(mic.name.as_str());
        mics = mics.child(
            div()
                .flex()
                .flex_col()
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(radius::CARD))
                .when(in_use, |d| d.bg(theme::palette().raised))
                .child(
                    div()
                        .truncate()
                        .text_color(color)
                        .child(format!("{}. {}", i + 1, mic.name)),
                )
                .child(theme::label(state, text::SMALL, theme::palette().text_dim)),
        );
    }
    let at_bottom = {
        let s = &app.ui.log_scroll;
        s.offset().y <= -s.max_offset().y + px(2.0)
    };
    if app.log.len() != app.ui.log_len {
        if at_bottom || app.ui.log_len == 0 {
            app.ui.log_scroll.scroll_to_bottom();
        }
        app.ui.log_len = app.log.len();
    }
    let mut log = div()
        .id("recording-log")
        .track_scroll(&app.ui.log_scroll)
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll();
    for line in &app.log {
        log = log.child(theme::label(
            line.clone(),
            text::SMALL,
            theme::palette().text_dim,
        ));
    }
    let note = "If this microphone disconnects, recording carries on with the next connected one in this order.";
    div()
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .child(theme::strong(
            "Microphones",
            text::HEADING,
            theme::palette().text_strong,
        ))
        .child(theme::dim(note))
        .child(mics.mt(px(12.0)).inspect_as("ranked microphones"))
        .child(
            div()
                .flex_none()
                .mt(px(15.0))
                .h(px(1.0))
                .bg(theme::palette().line),
        )
        .child(theme::strong("Log", text::SECTION, theme::palette().text_strong).mt(px(11.0)))
        .child(log.inspect_as("log"))
}
