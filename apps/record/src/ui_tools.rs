use gpui::{AnyElement, Context, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::space;
use ui_kit_gpui::widgets::divider;

use crate::app::{Action, App};
use crate::theme::{self, text};
use crate::ui_bar::{icon, icon_with};
use crate::ui_wave::{HEADER, INSET};

pub const HEIGHT: f32 = 40.0;
const CLOCK: f32 = 64.0;
const ZOOM_STEP: f64 = 1.5;

pub fn row(app: &App, cx: &mut Context<App>) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(HEIGHT))
        .bg(theme::palette().sidebar)
        .border_b_1()
        .border_color(theme::palette().line)
        .child(transport(app, cx).inspect_as("transport"))
        .child(tools(app, cx).inspect_as("tools"))
        .inspect_as("tools row")
        .into_any_element()
}

fn line() -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(space::CONTROL_HEIGHT))
}

fn transport(app: &App, cx: &mut Context<App>) -> gpui::Div {
    let recording = app.recording.is_some();
    let stopping = app.recording.as_ref().is_some_and(|r| r.stopping());
    let any = !app.project.tracks.is_empty();
    let (play, tip) = if app.play_position().is_some() {
        (glyph::STOP, "Stop   Space")
    } else {
        (glyph::PLAY, "Play   Space")
    };
    let (rec, rec_tip) = if recording {
        (glyph::STOP, "Stop recording   R")
    } else {
        (glyph::RECORD, "Record   R")
    };
    let pal = theme::palette();
    let (time, color) = match &app.recording {
        Some(r) => (r.live.seconds(), pal.danger_text),
        None => (app.play_position().unwrap_or(app.cursor), pal.text_strong),
    };
    line()
        .flex_none()
        .w(px(HEADER))
        .pl(px(INSET))
        .child(icon(
            "play",
            play,
            None,
            tip,
            !recording && any,
            cx,
            Action::TogglePlay,
        ))
        .child(icon(
            "record",
            rec,
            Some(pal.danger),
            rec_tip,
            !stopping,
            cx,
            Action::ToggleRecord,
        ))
        .child(
            theme::strong(theme::clock(time), text::BODY, color)
                .flex_none()
                .w(px(CLOCK))
                .whitespace_nowrap(),
        )
}

fn tools(app: &App, cx: &mut Context<App>) -> gpui::Div {
    let editing = app.recording.is_none();
    let some = editing && app.track().is_some();
    let range = some && app.selection.is_some();
    let pal = theme::palette();
    let magnet = if app.snap { pal.accent } else { pal.text_dim };
    let snap_tip = if app.snap {
        "Snapping on (hold Alt to bypass)"
    } else {
        "Snapping off"
    };
    line()
        .flex_1()
        .min_w_0()
        .pr(px(INSET))
        .child(icon(
            "split",
            glyph::SPLIT_HORIZONTAL,
            None,
            "Split at the cursor into a new track   S",
            some,
            cx,
            Action::Split,
        ))
        .child(icon(
            "cut",
            glyph::SCISSORS,
            None,
            "Cut the selection   Del",
            range,
            cx,
            Action::Cut,
        ))
        .child(icon(
            "trim",
            glyph::CROP,
            None,
            "Keep only the selection   Ctrl+T",
            range,
            cx,
            Action::Trim,
        ))
        .child(divider().mx(px(2.0)))
        .child(icon_with(
            "snap",
            glyph::MAGNET,
            Some(magnet),
            snap_tip,
            editing,
            cx,
            |app, _, _| app.snap = !app.snap,
        ))
        .child(div().flex_1())
        .child(icon_with(
            "zoom-out",
            glyph::ZOOM_OUT,
            None,
            "Zoom out   Ctrl+wheel",
            editing,
            cx,
            |app, _, _| {
                app.view.per_px *= ZOOM_STEP;
                app.view.fit = false;
            },
        ))
        .child(icon_with(
            "zoom-in",
            glyph::ZOOM_IN,
            None,
            "Zoom in   Ctrl+wheel",
            editing,
            cx,
            |app, _, _| {
                app.view.per_px /= ZOOM_STEP;
                app.view.fit = false;
            },
        ))
        .child(icon_with(
            "fit",
            glyph::ARROWS_OUT_HORIZONTAL,
            None,
            "Fit the project",
            editing,
            cx,
            |app, _, _| app.view.fit = true,
        ))
}
