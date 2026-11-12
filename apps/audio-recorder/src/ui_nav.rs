use eframe::egui::{CursorIcon, Key, PointerButton, Rect, Sense, Stroke, Ui, pos2};

use crate::app::App;
use crate::edit;
use crate::theme;

pub const BAR: f32 = 14.0;
const SNAP_PX: f64 = 8.0;
const MIN_THUMB: f32 = 24.0;

fn extent(app: &App, visible: f64) -> f64 {
    (app.project.end() * 1.1).max(visible)
}

pub fn navigate(app: &mut App, ui: &mut Ui, ruler: Rect, lanes: Rect, bar: Rect) {
    let width = ruler.width().max(1.0) as f64;
    let (zoom, scroll, pointer, middle, delta) = ui.input(|i| {
        (i.zoom_delta(), i.smooth_scroll_delta, i.pointer.hover_pos(), i.pointer.middle_down(), i.pointer.delta())
    });
    let over_lanes = pointer.is_some_and(|p| lanes.contains(p));
    let over_axis = pointer.is_some_and(|p| ruler.contains(p) || bar.contains(p));
    let mut pan = 0.0f64;

    if (over_lanes || over_axis)
        && zoom != 1.0
        && let Some(p) = pointer
    {
        let x = (p.x - ruler.left()).clamp(0.0, ruler.width()) as f64;
        let anchor = app.view.start + x * app.view.per_px;
        app.view.per_px = (app.view.per_px / zoom as f64).clamp(1e-5, 60.0);
        app.view.start = anchor - x * app.view.per_px;
        app.view.fit = false;
    }
    if over_lanes || over_axis {
        pan += scroll.x as f64;
    }
    if over_axis && zoom == 1.0 {
        pan += scroll.y as f64;
    }
    if middle && (over_lanes || over_axis) {
        pan += delta.x as f64;
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    }

    let axis = ui.interact(ruler, ui.scope_id().with("ruler"), Sense::click_and_drag());
    if axis.dragged_by(PointerButton::Primary) {
        pan += axis.drag_delta().x as f64;
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    } else if axis.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::Grab);
    }
    if axis.clicked()
        && let Some(p) = axis.interact_pointer_pos()
    {
        app.cursor = (app.view.start + (p.x - ruler.left()) as f64 * app.view.per_px).max(0.0);
    }

    if !ui.ctx().egui_wants_keyboard_input() && app.dialog.is_none() {
        let (left, right, home, end) = ui.input(|i| {
            (i.key_pressed(Key::ArrowLeft), i.key_pressed(Key::ArrowRight), i.key_pressed(Key::Home), i.key_pressed(Key::End))
        });
        if left {
            pan += width * 0.1;
        }
        if right {
            pan -= width * 0.1;
        }
        if home {
            app.view.start = 0.0;
            app.view.fit = false;
        }
        if end {
            app.view.start = app.project.end() - width * app.view.per_px * 0.9;
            app.view.fit = false;
        }
    }
    if pan != 0.0 {
        app.view.start -= pan * app.view.per_px;
        app.view.fit = false;
    }

    let visible = width * app.view.per_px;
    let total = extent(app, visible);
    let track = Rect::from_min_max(pos2(ruler.left(), bar.top()), pos2(ruler.right(), bar.bottom()));
    let w = track.width();
    let thumb_w = ((visible / total) as f32 * w).clamp(MIN_THUMB.min(w), w);
    let travel = (w - thumb_w).max(1.0);
    let max_start = (total - visible).max(0.0);
    let bar_response = ui.interact(track, ui.scope_id().with("hbar"), Sense::click_and_drag());
    if bar_response.dragged() {
        app.view.start += bar_response.drag_delta().x as f64 / travel as f64 * max_start;
        app.view.fit = false;
    } else if bar_response.clicked()
        && let Some(p) = bar_response.interact_pointer_pos()
    {
        app.view.start = ((p.x - track.left() - thumb_w / 2.0) / travel) as f64 * max_start;
        app.view.fit = false;
    }
    app.view.start = app.view.start.clamp(0.0, max_start);

    let painter = ui.painter_at(bar);
    painter.rect_filled(track, 0.0, theme::PANEL);
    let x = track.left() + (app.view.start / max_start.max(1e-9)) as f32 * travel;
    let thumb = Rect::from_min_max(pos2(x, track.top() + 3.0), pos2(x + thumb_w, track.bottom() - 3.0));
    let fill = if bar_response.hovered() || bar_response.dragged() { theme::LINE_STRONG } else { theme::RAISED_HOVER };
    painter.rect_filled(thumb, 4.0, fill);
}

pub fn snap_points(app: &App, skip: Option<u64>) -> Vec<f64> {
    let mut points = vec![0.0, app.cursor];
    for t in app.project.tracks.iter().filter(|t| Some(t.id) != skip) {
        points.push(t.offset);
        points.push(t.end());
        let rate = t.rate.max(1) as f64;
        points.extend(edit::boundaries(&t.keep()).into_iter().map(|b| t.offset + b as f64 / rate));
    }
    points
}

pub fn snap_to(app: &App, ui: &Ui, t: f64, points: &[f64]) -> Option<f64> {
    if !app.snap || ui.input(|i| i.modifiers.alt) {
        return None;
    }
    let reach = SNAP_PX * app.view.per_px;
    points
        .iter()
        .copied()
        .filter(|p| (p - t).abs() <= reach)
        .min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs()))
}

pub fn snap(app: &mut App, ui: &Ui, t: f64, points: &[f64]) -> f64 {
    match snap_to(app, ui, t, points) {
        Some(p) => {
            app.snap_guide = Some(p);
            p
        }
        None => t,
    }
}

pub fn guide(app: &App, ui: &Ui, area: Rect) {
    if let Some(g) = app.snap_guide {
        let x = area.left() + ((g - app.view.start) / app.view.per_px) as f32;
        if area.x_range().contains(x) {
            ui.painter_at(area).vline(x, area.y_range(), Stroke::new(1.0, theme::SIGNAL));
        }
    }
}
