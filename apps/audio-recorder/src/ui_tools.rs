use eframe::egui::{Align, Align2, Layout, Rect, Sense, Stroke, Ui, UiBuilder, pos2, vec2};
use ui_kit::widgets::{glyph, icon_button};

use crate::app::{Action, App};
use crate::theme;
use crate::ui_bar::icon;
use crate::ui_wave::{HEADER, INSET};

pub const HEIGHT: f32 = 40.0;
const CLOCK: f32 = 64.0;

pub fn row(app: &mut App, ui: &mut Ui, bar: Rect, actions: &mut Vec<Action>) {
    ui.painter().rect_filled(bar, 0.0, theme::PANEL);
    ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0, theme::LINE));
    let half = ui.spacing().interact_size.y / 2.0;
    let line = |left: f32, right: f32| {
        Rect::from_min_max(pos2(left, bar.center().y - half), pos2(right, bar.center().y + half))
    };
    let split = bar.left() + HEADER;
    let across = Layout::left_to_right(Align::Center);
    let mut corner = ui.new_child(UiBuilder::new().max_rect(line(bar.left() + INSET, split)).layout(across));
    transport(app, &mut corner, actions);
    let mut rest = ui.new_child(UiBuilder::new().max_rect(line(split, bar.right() - INSET)).layout(across));
    tools(app, &mut rest, actions);
}

fn transport(app: &App, ui: &mut Ui, actions: &mut Vec<Action>) {
    let recording = app.recording.is_some();
    let stopping = app.recording.as_ref().is_some_and(|r| r.stopping());
    let any = !app.project.tracks.is_empty();
    let (play, tip) = if app.play_position().is_some() { (glyph::STOP, "Stop   Space") } else { (glyph::PLAY, "Play   Space") };
    icon(ui, play, tip, !recording && any, actions, Action::TogglePlay);
    let (rec, tip) = if recording { (glyph::STOP, "Stop recording   R") } else { (glyph::RECORD, "Record   R") };
    if ui.add_enabled(!stopping, icon_button(rec, Some(theme::RECORD))).on_hover_text(tip).clicked() {
        actions.push(Action::ToggleRecord);
    }
    let (time, color) = match &app.recording {
        Some(r) => (r.live.seconds(), theme::RECORD_TEXT),
        None => (app.play_position().unwrap_or(app.cursor), theme::TEXT_STRONG),
    };
    let (slot, _) = ui.allocate_exact_size(vec2(CLOCK, ui.spacing().interact_size.y), Sense::hover());
    ui.painter().text(slot.left_center(), Align2::LEFT_CENTER, theme::clock(time), theme::strong(13.5), color);
}

fn tools(app: &mut App, ui: &mut Ui, actions: &mut Vec<Action>) {
    let editing = app.recording.is_none();
    let some = editing && app.track().is_some();
    let range = some && app.selection.is_some();
    icon(ui, glyph::SPLIT_HORIZONTAL, "Split at the cursor into a new track   S", some, actions, Action::Split);
    icon(ui, glyph::SCISSORS, "Cut the selection   Del", range, actions, Action::Cut);
    icon(ui, glyph::CROP, "Keep only the selection   Ctrl+T", range, actions, Action::Trim);
    ui.separator();
    let magnet = if app.snap { theme::SIGNAL } else { theme::TEXT_DIM };
    let tip = if app.snap { "Snapping on (hold Alt to bypass)" } else { "Snapping off" };
    if ui.add_enabled(editing, icon_button(glyph::MAGNET, Some(magnet))).on_hover_text(tip).clicked() {
        app.snap = !app.snap;
    }
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let fit = ui.add_enabled(editing, icon_button(glyph::ARROWS_OUT_HORIZONTAL, None));
        if fit.on_hover_text("Fit the project").clicked() {
            app.view.fit = true;
        }
        let closer = ui.add_enabled(editing, icon_button(glyph::ZOOM_IN, None));
        if closer.on_hover_text("Zoom in   Ctrl+wheel").clicked() {
            app.view.per_px /= 1.5;
            app.view.fit = false;
        }
        let wider = ui.add_enabled(editing, icon_button(glyph::ZOOM_OUT, None));
        if wider.on_hover_text("Zoom out   Ctrl+wheel").clicked() {
            app.view.per_px *= 1.5;
            app.view.fit = false;
        }
    });
}
