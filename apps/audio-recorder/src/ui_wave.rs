use std::sync::Arc;

use gpui::{
    AnyElement, Bounds, ClickEvent, Context, MouseButton, MouseDownEvent, Pixels, Rgba, Role, ScrollEvent, Window,
    canvas, div, fill, point, prelude::*, px, relative, size,
};
use ui_kit_gpui::glyph;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::{radius, space};

use crate::app::{Action, App, Loaded, Source};
use crate::audio::PEAK_BUCKET;
use crate::edit::{self, Span};
use crate::project::Track;
use crate::theme::{self, text};
use crate::ui_bar::icon;
use crate::ui_nav::{self, BAR, RULER, clamp_view, wave_width};

pub const HEADER: f32 = 180.0;
pub const INSET: f32 = 10.0;
const LANE: f32 = 96.0;
const GAP: f32 = 2.0;
const GROUP: f32 = 26.0;
const STRIP: f32 = 16.0;
const NAME_ROW: f32 = 16.0;
const NAME_GAP: f32 = 8.0;
const SIDE_ESTIMATE: f32 = 300.0;
const EMPTY_DROP: f32 = 0.3;

pub fn view(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let width = wave_width(app, f32::from(window.viewport_size().width) - SIDE_ESTIMATE);
    if app.view.fit {
        app.view.per_px = (app.project.end().max(1.0) * 1.05) / width;
        app.view.start = 0.0;
    }
    clamp_view(app);
    let area = app.ui.area.clone();
    let measure = canvas(
        move |bounds, window, _| {
            if area.get() != bounds {
                area.set(bounds);
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_full();

    if app.project.tracks.is_empty() {
        let hint = "Press R to record, or import MP3, OGG, FLAC or WAV files. Imported files are referenced, never changed.";
        return div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .px(px(space::DIALOG_PAD))
            .child(measure)
            .child(div().flex_none().h(relative(EMPTY_DROP)))
            .child(theme::strong("No tracks yet", text::HEADING, theme::palette().text_strong))
            .child(theme::dim(hint).text_center())
            .inspect_as("empty state")
            .into_any_element();
    }

    let lanes = lanes(app, cx);
    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .child(measure)
        .child(ui_nav::ruler(app, cx))
        .child(lanes)
        .child(ui_nav::scrollbar(app, cx))
        .children(ui_nav::guide(app))
        .on_scroll(cx.listener(|app, e: &ScrollEvent, _, cx| {
            if ui_nav::wheel(app, e) {
                cx.stop_propagation();
                cx.notify();
            }
        }))
        .on_mouse_down(MouseButton::Middle, cx.listener(|app, e: &MouseDownEvent, _, cx| {
            app.ui.gesture = Some(crate::ui_gesture::Gesture::Pan { last: f32::from(e.position.x) });
            cx.notify();
        }))
        .into_any_element()
}

fn lanes(app: &mut App, cx: &mut Context<App>) -> AnyElement {
    let groups = app.project.group_names();
    let tracks = app.project.tracks.clone();
    let viewport = f32::from(app.ui.area.get().size.height) - RULER - BAR;
    let mut rows = Vec::new();
    let mut y = 0.0;
    let mut reveal = None;
    for group in &groups {
        let members: Vec<&Track> = tracks.iter().filter(|t| &t.group == group).collect();
        rows.push(group_row(group, members.len(), cx));
        y += GROUP;
        for track in members {
            if app.reveal_take && app.fresh_takes.last() == Some(&track.id) {
                reveal = Some(y + (LANE + GAP) / 2.0);
            }
            rows.push(lane(app, track, cx));
            y += LANE + GAP;
        }
    }
    let max_scroll = (y - viewport).max(0.0);
    if let Some(center) = reveal
        && viewport > 0.0
    {
        app.ui.scroll_y = center - viewport / 2.0;
        app.reveal_take = false;
    }
    app.ui.scroll_y = app.ui.scroll_y.clamp(0.0, max_scroll);
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .child(div().absolute().left_0().right_0().top(px(-app.ui.scroll_y)).flex().flex_col().children(rows))
        .inspect_as("lanes")
        .into_any_element()
}

fn group_row(name: &str, count: usize, cx: &mut Context<App>) -> AnyElement {
    let tracks = if count == 1 { "1 track".to_string() } else { format!("{count} tracks") };
    div()
        .id(gpui::SharedString::from(format!("group-{name}")))
        .role(Role::Group)
        .aria_label(format!("Group {name}"))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(GROUP))
        .px(px(INSET))
        .bg(theme::palette().panel)
        .border_b_1()
        .border_color(theme::palette().line)
        .whitespace_nowrap()
        .child(theme::strong(name.to_owned(), text::BODY, theme::palette().text_strong))
        .child(theme::label(tracks, text::SMALL, theme::palette().text_dim))
        .on_mouse_down(MouseButton::Right, cx.listener(|app, e: &MouseDownEvent, window, cx| {
            let items = crate::ui_side::group_menu(cx);
            app.open_menu(e.position, items, window, cx);
            cx.notify();
        }))
        .into_any_element()
}

fn header(app: &App, track: &Track, cx: &mut Context<App>) -> AnyElement {
    let id = track.id;
    let selected = app.selected == Some(id);
    let group = track.group.clone();
    let alone = app.playing_track() == Some(id);
    let (play, play_tip) = if alone { (glyph::STOP, "Stop") } else { (glyph::PLAY, "Play only this track") };
    let mute_color = if track.muted { theme::palette().danger_text } else { theme::palette().text_dim };
    let mute_glyph = if track.muted { glyph::SPEAKER_MUTED } else { glyph::SPEAKER_HIGH };
    let solo_color = if track.solo { theme::palette().accent } else { theme::palette().text_dim };
    let name_row = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(space::ITEM_X))
        .h(px(NAME_ROW))
        .line_height(px(NAME_ROW))
        .whitespace_nowrap()
        .child(theme::strong(track.name.clone(), text::BODY, theme::palette().text_strong).min_w_0().truncate())
        .child(
            theme::label(theme::clock(track.seconds()), text::SMALL, if selected { theme::palette().text } else { theme::palette().text_dim })
                .flex_none(),
        );
    let buttons = div()
        .flex()
        .gap(px(space::ITEM_X))
        .child(icon(("lane-play", id), play, alone.then_some(theme::palette().success), play_tip, true, cx, Action::PlayTrack(id)))
        .child(icon(("lane-mute", id), mute_glyph, Some(mute_color), "Mute   M", true, cx, Action::Mute(id)))
        .child(icon(("lane-solo", id), glyph::HEADPHONES, Some(solo_color), "Solo", true, cx, Action::Solo(id)));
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
        .bg(if selected { theme::palette().select } else { theme::palette().panel })
        .child(name_row)
        .child(buttons)
        .on_click(cx.listener(move |app, e: &ClickEvent, window, cx| {
            app.apply(Action::Select(id), window, cx);
            if e.click_count() == 2 {
                app.apply(Action::BeginRename(id), window, cx);
            }
            cx.notify();
        }))
        .on_mouse_down(MouseButton::Right, cx.listener(move |app, e: &MouseDownEvent, window, cx| {
            let items = crate::ui_side::track_menu(app, id, &group, cx);
            app.open_menu(e.position, items, window, cx);
            cx.notify();
        }))
        .into_any_element()
}

struct Paint {
    track: Track,
    loaded: Option<Arc<Loaded>>,
    start: f64,
    per_px: f64,
    selected: bool,
    selection: Option<(f64, f64)>,
    cursor: f64,
    play: Option<f64>,
    color: Rgba,
}

fn lane(app: &App, track: &Track, cx: &mut Context<App>) -> AnyElement {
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
    let note = match source {
        Some(Source::Ready(_)) => None,
        Some(Source::Failed(e)) => Some(
            div()
                .flex()
                .flex_col()
                .items_center()
                .child(theme::label("Source file missing or unreadable", 12.0, theme::palette().danger_text))
                .child(theme::label(e.clone(), 11.0, theme::palette().text_dim)),
        ),
        _ => Some(div().child(theme::label("Reading...", 12.0, theme::palette().text_dim))),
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
    let wave = canvas(|_, _, _| (), move |bounds, (), window, _| paint_lane(&paint, bounds, window)).absolute().size_full();
    let strip = div()
        .absolute()
        .top_0()
        .left(px(body_left))
        .w(px(body_width))
        .h(px(STRIP))
        .on_mouse_down(MouseButton::Left, cx.listener(move |app, e: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            app.press_wave(id, f32::from(e.position.x), e.modifiers.alt, true);
            cx.notify();
        }));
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
        .on_mouse_down(MouseButton::Left, cx.listener(move |app, e: &MouseDownEvent, _, cx| {
            app.press_wave(id, f32::from(e.position.x), e.modifiers.alt, false);
            cx.notify();
        }));
    div()
        .flex_none()
        .h(px(LANE + GAP))
        .child(div().flex().h(px(LANE)).child(header(app, track, cx)).child(area))
        .inspect_as("lane")
        .into_any_element()
}

fn quad(window: &mut Window, x: f32, top: Pixels, width: f32, height: Pixels, color: Rgba) {
    window.paint_quad(fill(Bounds::new(point(px(x), top), size(px(width), height)), color));
}

fn paint_lane(p: &Paint, area: Bounds<Pixels>, window: &mut Window) {
    let left = f32::from(area.origin.x);
    let right = left + f32::from(area.size.width);
    let x_of = |t: f64| left + ((t - p.start) / p.per_px) as f32;
    let track = &p.track;
    let bx0 = x_of(track.offset).max(left);
    let bx1 = x_of(track.end()).min(right);
    let pal = theme::palette();
    if bx1 > bx0 {
        let body = Bounds::new(point(px(bx0), area.origin.y), size(px(bx1 - bx0), area.size.height));
        let strip = Bounds::new(body.origin, size(body.size.width, px(STRIP)));
        let fill_color = if p.selected { pal.raised } else { pal.panel };
        window.paint_quad(fill(body, fill_color).corner_radii(px(radius::ROW)));
        window.paint_quad(fill(strip, pal.raised_hover).corner_radii(px(radius::ROW)));
        let wave = Bounds::new(point(body.origin.x, body.origin.y + px(STRIP)), size(body.size.width, body.size.height - px(STRIP)));
        if let Some(loaded) = &p.loaded {
            draw_wave(window, wave, p, loaded, left);
        }
        let rate = track.rate.max(1) as f64;
        for b in edit::boundaries(&track.keep()) {
            let x = x_of(track.offset + b as f64 / rate);
            if (bx0..bx1).contains(&x) {
                quad(window, x - 0.5, wave.origin.y, 1.0, wave.size.height, pal.line_strong);
            }
        }
    }
    if p.selected
        && let Some((a, b)) = p.selection
    {
        let (sa, sb) = (x_of(a).max(left), x_of(b).min(right));
        if sb > sa {
            quad(window, sa, area.origin.y, sb - sa, area.size.height, theme::tint(pal.accent, theme::selection_alpha()));
        }
    }
    marker(window, area, x_of(p.cursor), pal.text, 1.0);
    if let Some(at) = p.play {
        marker(window, area, x_of(at), pal.success, 2.0);
    }
}

fn marker(window: &mut Window, area: Bounds<Pixels>, x: f32, color: Rgba, width: f32) {
    let left = f32::from(area.origin.x);
    if (left..left + f32::from(area.size.width)).contains(&x) {
        quad(window, x - width / 2.0, area.origin.y, width, area.size.height, color);
    }
}

fn draw_wave(window: &mut Window, wave: Bounds<Pixels>, p: &Paint, loaded: &Loaded, area_left: f32) {
    let track = &p.track;
    let keep = track.keep();
    let rate = track.rate.max(1) as f64;
    let total = edit::length(&keep);
    let mid = f32::from(wave.center().y);
    let half = f32::from(wave.size.height) / 2.0 - 4.0;
    let frames_per_px = p.per_px * rate;
    let t_at = |x: f32| (p.start + (x - area_left) as f64 * p.per_px).max(0.0);
    let (from, to) = (f32::from(wave.origin.x) as i32, f32::from(wave.origin.x + wave.size.width) as i32);
    // PERF: one 1-px quad per column instead of a path per segment.
    for x in from..to {
        let l0 = ((t_at(x as f32) - track.offset) * rate).max(0.0) as u64;
        let l1 = (l0 as f64 + frames_per_px).max(l0 as f64 + 1.0) as u64;
        if l0 >= total {
            break;
        }
        if let Some((lo, hi)) = column(&keep, loaded, l0, l1.min(total), frames_per_px) {
            let top = mid - hi * half;
            let bottom = mid - lo * half + 1.0;
            quad(window, x as f32, px(top), 1.0, px((bottom - top).max(1.0)), p.color);
        }
    }
}

fn column(keep: &[Span], loaded: &Loaded, t0: u64, t1: u64, frames_per_px: f64) -> Option<(f32, f32)> {
    let mut acc: Option<(f32, f32)> = None;
    let mut add = |lo: f32, hi: f32| {
        acc = Some(acc.map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))));
    };
    let pcm = &loaded.pcm;
    let ch = pcm.channels.max(1) as usize;
    for span in edit::slice(keep, t0, t1) {
        let (s0, s1) = (span.start, span.end.min(pcm.frames()));
        if s0 >= s1 {
            continue;
        }
        if frames_per_px >= PEAK_BUCKET as f64 {
            let last = (((s1 - 1) / PEAK_BUCKET) as usize).min(loaded.peaks.len().saturating_sub(1));
            for &(l, h) in loaded.peaks.get((s0 / PEAK_BUCKET) as usize..=last)? {
                add(l, h);
            }
        } else {
            for f in pcm.samples[s0 as usize * ch..s1 as usize * ch].chunks_exact(ch) {
                let v = f.iter().sum::<f32>() / ch as f32;
                add(v, v);
            }
        }
    }
    acc
}
