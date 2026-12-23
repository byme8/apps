use gpui::{
    AnyElement, ClickEvent, Context, MouseButton, MouseDownEvent, Role, canvas, div, prelude::*, px,
};
use ui_kit_gpui::glyph;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::space;

use crate::app::{Action, App, Source};
use crate::project::Track;
use crate::theme::{self, text};
use crate::ui_bar::icon;
use crate::ui_wave::{GAP, HEADER, INSET, LANE};
use crate::ui_wave_paint::{Paint, paint_lane};

pub const STRIP: f32 = 16.0;
const NAME_ROW: f32 = 16.0;
const NAME_GAP: f32 = 8.0;

fn header(app: &App, track: &Track, cx: &mut Context<App>) -> AnyElement {
    let id = track.id;
    let selected = app.selected == Some(id);
    let group = track.group.clone();
    let alone = app.playing_track() == Some(id);
    let (play, play_tip) = if alone {
        (glyph::STOP, "Stop")
    } else {
        (glyph::PLAY, "Play only this track")
    };
    let mute_color = if track.muted {
        theme::palette().danger_text
    } else {
        theme::palette().text_dim
    };
    let mute_glyph = if track.muted {
        glyph::SPEAKER_MUTED
    } else {
        glyph::SPEAKER_HIGH
    };
    let solo_color = if track.solo {
        theme::palette().accent
    } else {
        theme::palette().text_dim
    };
    let name_row = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(space::ITEM_X))
        .h(px(NAME_ROW))
        .line_height(px(NAME_ROW))
        .whitespace_nowrap()
        .child(
            theme::strong(track.name.clone(), text::BODY, theme::palette().text_strong)
                .min_w_0()
                .truncate(),
        )
        .child(
            theme::label(
                theme::clock(track.seconds()),
                text::SMALL,
                if selected {
                    theme::palette().text
                } else {
                    theme::palette().text_dim
                },
            )
            .flex_none(),
        );
    let buttons = div()
        .flex()
        .gap(px(space::ITEM_X))
        .child(icon(
            ("lane-play", id),
            play,
            alone.then_some(theme::palette().success),
            play_tip,
            true,
            cx,
            Action::PlayTrack(id),
        ))
        .child(icon(
            ("lane-mute", id),
            mute_glyph,
            Some(mute_color),
            "Mute   M",
            true,
            cx,
            Action::Mute(id),
        ))
        .child(icon(
            ("lane-solo", id),
            glyph::HEADPHONES,
            Some(solo_color),
            "Solo",
            true,
            cx,
            Action::Solo(id),
        ));
    div()
        .id(("lane-head", id))
        .role(Role::Button)
        .aria_label(format!("Track {}", track.name))
        .flex()
        .flex_col()
        .flex_none()
        .justify_center()
        .gap(px(NAME_GAP))
        .w(px(HEADER))
        .h(px(LANE))
        .px(px(INSET))
        .bg(if selected {
            theme::palette().select
        } else {
            theme::palette().popover
        })
        .child(name_row)
        .child(buttons)
        .on_click(cx.listener(move |app, e: &ClickEvent, window, cx| {
            app.apply(Action::Select(id), window, cx);
            if e.click_count() == 2 {
                app.apply(Action::BeginRename(id), window, cx);
            }
            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |app, e: &MouseDownEvent, window, cx| {
                let items = crate::ui_side::track_menu(app, id, &group, cx);
                app.open_menu(e.position, items, window, cx);
                cx.notify();
            }),
        )
        .into_any_element()
}

pub fn lane(app: &App, track: &Track, cx: &mut Context<App>) -> AnyElement {
    let id = track.id;
    let (start, per_px) = (app.view.start, app.view.per_px);
    let selected = app.selected == Some(id);
    let fresh = app.fresh_takes.contains(&id);
    let pal = theme::palette();
    let color = match (track.muted, fresh) {
        (true, _) => pal.text_dim,
        (false, true) => theme::lerp(pal.danger, pal.accent, app.phase.take),
        (false, false) => pal.accent,
    };
    let source = app.source(track);
    let loaded = match source {
        Some(Source::Ready(l)) => Some(l.clone()),
        _ => None,
    };
    let x0 = ((track.offset - start) / per_px) as f32;
    let x1 = ((track.end() - start) / per_px) as f32;
    let body_left = x0.max(0.0);
    let body_width = (x1 - body_left).max(0.0);
    let quiet = if selected { pal.text } else { pal.text_dim };
    let note = match source {
        Some(Source::Ready(_)) => None,
        Some(Source::Failed(e)) => Some(
            div()
                .flex()
                .flex_col()
                .items_center()
                .child(theme::label(
                    "Source file missing or unreadable",
                    12.0,
                    theme::palette().danger_text,
                ))
                .child(theme::label(e.clone(), 11.0, quiet)),
        ),
        _ => Some(div().child(theme::label("Reading...", 12.0, quiet))),
    };
    let paint = Paint {
        track: track.clone(),
        loaded,
        start,
        per_px,
        selected,
        selection: app.selection,
        cursor: app.cursor,
        play: app.play_position(),
        color,
    };
    let wave = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| paint_lane(&paint, bounds, window),
    )
    .absolute()
    .size_full();
    let strip = div()
        .absolute()
        .top_0()
        .left(px(body_left))
        .w(px(body_width))
        .h(px(STRIP))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |app, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                app.press_wave(id, f32::from(e.position.x), e.modifiers.alt, true);
                cx.notify();
            }),
        );
    let overlay = note.map(|n| {
        div()
            .absolute()
            .left(px(body_left))
            .w(px(body_width))
            .top(px(STRIP))
            .bottom_0()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .whitespace_nowrap()
            .child(n)
    });
    let area = div()
        .id(("lane-wave", id))
        .role(Role::Group)
        .aria_label(format!("Waveform of {}", track.name))
        .relative()
        .flex_1()
        .min_w_0()
        .h(px(LANE))
        .overflow_hidden()
        .child(wave)
        .children(overlay)
        .child(strip)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |app, e: &MouseDownEvent, _, cx| {
                app.press_wave(id, f32::from(e.position.x), e.modifiers.alt, false);
                cx.notify();
            }),
        );
    div()
        .flex_none()
        .h(px(LANE + GAP))
        .child(
            div()
                .flex()
                .h(px(LANE))
                .child(header(app, track, cx).inspect_as("lane header"))
                .child(area.inspect_as("waveform")),
        )
        .inspect_as("lane")
        .into_any_element()
}
