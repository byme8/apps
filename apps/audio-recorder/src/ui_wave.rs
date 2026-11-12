use eframe::egui::{self, Align, Align2, Color32, Layout, Rect, RichText, Sense, Stroke, Ui, UiBuilder, pos2, vec2};
use ui_kit::widgets::{glyph, icon_button, strong_text};

use crate::app::{Action, App, Drag, Loaded, Source};
use crate::audio::PEAK_BUCKET;
use crate::edit::{self, Span};
use crate::project::Track;
use crate::{theme, ui_nav};

pub const HEADER: f32 = 180.0;
pub const INSET: f32 = 10.0;
const RULER: f32 = 22.0;
const LANE: f32 = 96.0;
const GAP: f32 = 2.0;
const GROUP: f32 = 26.0;
const STRIP: f32 = 16.0;
const NAME_ROW: f32 = 16.0;
const NAME_GAP: f32 = 8.0;
const HEAD_CONTENT: f32 = NAME_ROW + NAME_GAP + 28.0;

pub fn view(app: &mut App, ui: &mut Ui, actions: &mut Vec<Action>) {
    let full = ui.available_rect_before_wrap();
    let width = (full.width() - HEADER).max(1.0) as f64;
    if app.view.fit {
        app.view.per_px = (app.project.end().max(1.0) * 1.05) / width;
        app.view.start = 0.0;
    }
    let top = full.top();

    if app.project.tracks.is_empty() {
        ui.add_space(full.height() * 0.3);
        ui.vertical_centered(|ui| {
            ui.label(strong_text("No tracks yet", 20.0).color(theme::TEXT_STRONG));
            let hint = "Press R to record, or import MP3, OGG, FLAC or WAV files. Imported files are referenced, never changed.";
            ui.label(RichText::new(hint).color(theme::TEXT_DIM));
        });
        return;
    }

    let ruler_rect = Rect::from_min_max(pos2(full.left() + HEADER, top), pos2(full.right(), top + RULER));
    let lanes_rect = Rect::from_min_max(pos2(full.left(), top + RULER), pos2(full.right(), full.bottom() - ui_nav::BAR));
    let bar_rect = Rect::from_min_max(pos2(full.left(), full.bottom() - ui_nav::BAR), full.max);
    app.snap_guide = None;
    ui_nav::navigate(app, ui, ruler_rect, lanes_rect, bar_rect);
    let (start, per_px) = (app.view.start, app.view.per_px);
    ruler(&ui.painter_at(ruler_rect), ruler_rect, start, per_px);

    let groups = app.project.group_names();
    let tracks = app.project.tracks.clone();
    let mut ui_lanes = ui.new_child(UiBuilder::new().max_rect(lanes_rect));
    egui::ScrollArea::vertical().auto_shrink(false).show(&mut ui_lanes, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for group in &groups {
            let members: Vec<&Track> = tracks.iter().filter(|t| &t.group == group).collect();
            group_row(ui, group, members.len(), actions);
            for track in members {
                lane(app, ui, track, start, per_px, actions);
            }
        }
    });
    let wave_column = Rect::from_min_max(pos2(ruler_rect.left(), ruler_rect.top()), lanes_rect.max);
    ui_nav::guide(app, ui, wave_column);
    if app.play_position().is_some() {
        ui.ctx().request_repaint();
    }
}

fn group_row(ui: &mut Ui, name: &str, count: usize, actions: &mut Vec<Action>) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), GROUP), Sense::click());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, theme::PANEL);
    painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, theme::LINE));
    let at = pos2(rect.left() + INSET, rect.center().y);
    let drawn = painter.text(at, Align2::LEFT_CENTER, name, theme::strong(13.5), theme::TEXT_STRONG);
    let tracks = if count == 1 { "1 track".to_string() } else { format!("{count} tracks") };
    painter.text(pos2(drawn.right() + 8.0, at.y), Align2::LEFT_CENTER, tracks, theme::body(11.5), theme::TEXT_DIM);
    response.context_menu(|ui| crate::ui_side::group_menu(ui, actions));
}

fn lane(app: &mut App, ui: &mut Ui, track: &Track, start: f64, per_px: f64, actions: &mut Vec<Action>) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), LANE + GAP), Sense::hover());
    let header = Rect::from_min_size(rect.min, vec2(HEADER, LANE));
    let wave_area = Rect::from_min_max(pos2(rect.left() + HEADER, rect.top()), pos2(rect.right(), rect.top() + LANE));
    let selected = app.selected == Some(track.id);
    let fresh = app.fresh_takes.contains(&track.id);
    if app.reveal_take && app.fresh_takes.last() == Some(&track.id) {
        ui.scroll_to_rect(rect, Some(Align::Center));
        app.reveal_take = false;
    }
    let painter = ui.painter_at(rect);

    painter.rect_filled(header, 0.0, if selected { theme::SELECT } else { theme::PANEL });
    let head = ui.interact(header, ui.scope_id().with(("head", track.id)), Sense::click());
    if head.clicked() {
        actions.push(Action::Select(track.id));
    }
    if head.double_clicked() {
        actions.push(Action::BeginRename(track.id));
    }
    head.context_menu(|ui| crate::ui_side::track_menu(app, ui, track.id, &track.group, actions));
    let inner = header.shrink2(vec2(INSET, (LANE - HEAD_CONTENT) / 2.0));
    let mut controls = ui.new_child(UiBuilder::new().max_rect(inner));
    let name_row = vec2(inner.width(), NAME_ROW);
    controls.allocate_ui_with_layout(name_row, Layout::left_to_right(Align::Center), |ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let length = RichText::new(theme::clock(track.seconds())).size(11.5);
            let length = length.color(if selected { theme::TEXT } else { theme::TEXT_DIM });
            ui.add(egui::Label::new(length).selectable(false));
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let name = strong_text(&track.name, 13.5).color(theme::TEXT_STRONG);
                ui.add(egui::Label::new(name).selectable(false).truncate());
            });
        });
    });
    controls.add_space(NAME_GAP);
    controls.horizontal(|ui| {
        let alone = app.playing_track() == Some(track.id);
        let (sym, tip) = if alone { (glyph::STOP, "Stop") } else { (glyph::PLAY, "Play only this track") };
        let play = ui.add(icon_button(sym, alone.then_some(theme::GOOD)));
        if play.on_hover_text(tip).clicked() {
            actions.push(Action::PlayTrack(track.id));
        }
        let mute_color = if track.muted { theme::RECORD_TEXT } else { theme::TEXT_DIM };
        let mute_glyph = if track.muted { glyph::SPEAKER_MUTED } else { glyph::SPEAKER_HIGH };
        if ui.add(icon_button(mute_glyph, Some(mute_color))).on_hover_text("Mute   M").clicked() {
            actions.push(Action::Mute(track.id));
        }
        let solo_color = if track.solo { theme::SIGNAL } else { theme::TEXT_DIM };
        if ui.add(icon_button(glyph::HEADPHONES, Some(solo_color))).on_hover_text("Solo").clicked() {
            actions.push(Action::Solo(track.id));
        }
    });

    painter.rect_filled(wave_area, 0.0, theme::CANVAS);
    let x_of = |t: f64| wave_area.left() + ((t - start) / per_px) as f32;
    let t_at = |x: f32| (start + (x - wave_area.left()) as f64 * per_px).max(0.0);
    let body = Rect::from_x_y_ranges(x_of(track.offset)..=x_of(track.end()), wave_area.y_range()).intersect(wave_area);
    let strip = Rect::from_min_max(body.min, pos2(body.right(), body.top() + STRIP));
    painter.rect_filled(body, 4.0, if selected { theme::RAISED } else { theme::PANEL });
    painter.rect_filled(strip, 4.0, theme::RAISED_HOVER);

    let response = ui.interact(wave_area, ui.scope_id().with(("wave", track.id)), Sense::click_and_drag());
    if let Some(p) = response.interact_pointer_pos() {
        let t = t_at(p.x);
        if response.drag_started_by(egui::PointerButton::Primary) {
            app.selected = Some(track.id);
            app.drag = Some(if strip.contains(p) {
                app.begin_edit();
                Drag::Move { track: track.id, grab: t - track.offset }
            } else {
                let points = ui_nav::snap_points(app, None);
                Drag::Select(ui_nav::snap(app, ui, t, &points))
            });
        }
        if response.dragged_by(egui::PointerButton::Primary) {
            match app.drag {
                Some(Drag::Move { track: id, grab }) => {
                    let points = ui_nav::snap_points(app, Some(id));
                    let len = track.seconds();
                    let from = (t - grab).max(0.0);
                    let by_start = ui_nav::snap_to(app, ui, from, &points).map(|p| p - from);
                    let by_end = ui_nav::snap_to(app, ui, from + len, &points).map(|p| p - (from + len));
                    let shift = match (by_start, by_end) {
                        (Some(a), Some(b)) => Some(if a.abs() <= b.abs() { a } else { b }),
                        (a, b) => a.or(b),
                    };
                    let offset = (from + shift.unwrap_or(0.0)).max(0.0);
                    if let Some(s) = shift {
                        app.snap_guide = Some(if by_start == Some(s) { offset } else { offset + len });
                    }
                    if let Some(tr) = app.project.track_mut(id) {
                        tr.offset = offset;
                    }
                }
                Some(Drag::Select(anchor)) if (anchor - t).abs() > per_px => {
                    let points = ui_nav::snap_points(app, None);
                    let t = ui_nav::snap(app, ui, t, &points);
                    app.selection = Some((anchor.min(t), anchor.max(t)));
                }
                _ => {}
            }
        }
        if response.clicked() {
            actions.push(Action::Select(track.id));
            app.cursor = t;
            app.selection = None;
            if app.play_position().is_some() {
                actions.push(Action::PlayFrom(t));
            }
        }
    }
    if response.drag_stopped() {
        app.drag = None;
    }

    let wave = Rect::from_min_max(pos2(body.left(), strip.bottom()), body.max);
    let color = match (track.muted, fresh) {
        (true, _) => theme::TEXT_DIM,
        (false, true) => theme::RECORD.lerp_to_gamma(theme::SIGNAL, app.phase.take),
        (false, false) => theme::SIGNAL,
    };
    match app.source(track) {
        Some(Source::Ready(loaded)) => draw_wave(&painter, wave, track, loaded, t_at, per_px, color),
        Some(Source::Failed(e)) => {
            let at = wave.center();
            painter.text(at, Align2::CENTER_BOTTOM, "Source file missing or unreadable", theme::body(12.0), theme::RECORD_TEXT);
            painter.text(at, Align2::CENTER_TOP, e, theme::body(11.0), theme::TEXT_DIM);
        }
        _ => {
            painter.text(wave.center(), Align2::CENTER_CENTER, "Reading...", theme::body(12.0), theme::TEXT_DIM);
        }
    }
    let rate = track.rate.max(1) as f64;
    for b in edit::boundaries(&track.keep()) {
        let x = x_of(track.offset + b as f64 / rate);
        if wave.x_range().contains(x) {
            painter.vline(x, wave.y_range(), Stroke::new(1.0, theme::LINE_STRONG));
        }
    }
    if selected && let Some((a, b)) = app.selection {
        let r = Rect::from_x_y_ranges(x_of(a)..=x_of(b), wave_area.y_range()).intersect(wave_area);
        painter.rect_filled(r, 0.0, theme::tint(theme::SIGNAL, 0.18));
    }
    marker(&painter, wave_area, x_of(app.cursor), theme::TEXT, 1.0);
    if let Some(p) = app.play_position() {
        marker(&painter, wave_area, x_of(p), theme::GOOD, 2.0);
    }
}

fn draw_wave(painter: &egui::Painter, wave: Rect, track: &Track, loaded: &Loaded, t_at: impl Fn(f32) -> f64, per_px: f64, color: Color32) {
    let keep = track.keep();
    let rate = track.rate.max(1) as f64;
    let total = edit::length(&keep);
    let mid = wave.center().y;
    let half = wave.height() / 2.0 - 4.0;
    let frames_per_px = per_px * rate;
    for x in wave.left() as i32..wave.right() as i32 {
        let l0 = ((t_at(x as f32) - track.offset) * rate).max(0.0) as u64;
        let l1 = (l0 as f64 + frames_per_px).max(l0 as f64 + 1.0) as u64;
        if l0 >= total {
            break;
        }
        if let Some((lo, hi)) = column(&keep, loaded, l0, l1.min(total), frames_per_px) {
            let px = x as f32 + 0.5;
            painter.line_segment([pos2(px, mid - hi * half), pos2(px, mid - lo * half + 1.0)], Stroke::new(1.0, color));
        }
    }
}

fn marker(painter: &egui::Painter, area: Rect, x: f32, color: Color32, width: f32) {
    if area.x_range().contains(x) {
        painter.vline(x, area.y_range(), Stroke::new(width, color));
    }
}

fn ruler(painter: &egui::Painter, rect: Rect, start: f64, per_px: f64) {
    const STEPS: [f64; 14] = [0.01, 0.05, 0.1, 0.5, 1.0, 2.0, 5.0, 10.0, 30.0, 60.0, 120.0, 300.0, 600.0, 1800.0];
    let step = STEPS.into_iter().find(|s| s / per_px >= 90.0).unwrap_or(3600.0);
    let end = start + rect.width() as f64 * per_px;
    let mut s = (start / step).ceil() * step;
    while s <= end {
        let x = rect.left() + ((s - start) / per_px) as f32;
        painter.vline(x, rect.bottom() - 6.0..=rect.bottom(), Stroke::new(1.0, theme::LINE_STRONG));
        let label = if step < 1.0 { format!("{s:.2}") } else { theme::clock(s).trim_end_matches(".00").to_string() };
        let galley = painter.layout_no_wrap(label, theme::body(11.5), theme::TEXT_DIM);
        if x + 3.0 + galley.size().x <= rect.right() {
            painter.galley(pos2(x + 3.0, rect.top() + 2.0), galley, theme::TEXT_DIM);
        }
        s += step;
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
