use eframe::egui::{self, Color32, Margin, RichText, ScrollArea, Sense, Ui, UiBuilder, pos2, vec2};
use ui_kit::motion::ease;
use ui_kit::widgets::strong_text;

use crate::app::App;
use crate::theme;
use crate::ui_bar::{mic_state, recording_device};

const LANES_OUT: f64 = 0.12;
const LIVE_IN: f64 = 0.20;
const LANES_BACK: f64 = 0.24;
const TAKE_BLEND: f64 = 0.40;
const RISE: f32 = 8.0;
const INSET: f32 = 18.0;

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

pub fn live(app: &App, ui: &mut Ui) {
    let Some(rec) = &app.recording else { return };
    let shown = app.phase.live;
    let area = ui.available_rect_before_wrap().shrink(INSET).translate(vec2(0.0, (1.0 - shown) * RISE));
    let mut ui = ui.new_child(UiBuilder::new().max_rect(area));
    ui.set_opacity(shown);
    ui.label(strong_text("Recording", 20.0).color(theme::RECORD_TEXT));
    let source = recording_device(app).unwrap_or_else(|| "Waiting for a microphone".into());
    ui.label(RichText::new(source).color(theme::TEXT_DIM));
    ui.add_space(8.0);
    ui.label(strong_text(theme::clock(rec.live.seconds()), 64.0).color(theme::TEXT_STRONG));
    ui.add_space(12.0);
    let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, theme::PANEL);
    let peaks = rec.live.peaks.lock().unwrap();
    let shown = &peaks[peaks.len().saturating_sub(rect.width() as usize)..];
    let mid = rect.center().y;
    let half = rect.height() / 2.0 - 4.0;
    for (i, (lo, hi)) in shown.iter().enumerate() {
        let x = rect.left() + i as f32 + 0.5;
        painter.line_segment(
            [pos2(x, mid - hi * half), pos2(x, mid - lo * half + 1.0)],
            egui::Stroke::new(1.0, theme::RECORD),
        );
    }
}

pub fn side(app: &App, ui: &mut Ui) {
    ui.label(strong_text("Microphones", 20.0).color(theme::TEXT_STRONG));
    let note = "If this microphone disconnects, recording carries on with the next connected one in this order.";
    ui.label(RichText::new(note).color(theme::TEXT_DIM));
    ui.add_space(12.0);
    let active = recording_device(app);
    for (i, mic) in app.settings.priority.iter().filter(|m| m.enabled).enumerate() {
        let (color, state) = mic_state(app, mic);
        let in_use = active.as_deref() == Some(mic.name.as_str());
        egui::Frame::new()
            .fill(if in_use { theme::RAISED } else { Color32::TRANSPARENT })
            .corner_radius(5)
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.take_available_width();
                ui.add(egui::Label::new(RichText::new(format!("{}. {}", i + 1, mic.name)).color(color)).truncate());
                ui.label(RichText::new(state).color(theme::TEXT_DIM).size(11.5));
            });
    }
    ui.add_space(12.0);
    ui.separator();
    ui.add_space(8.0);
    ui.label(strong_text("Log", 14.5).color(theme::TEXT_STRONG));
    ScrollArea::vertical().auto_shrink(false).stick_to_bottom(true).show(ui, |ui| {
        for line in &app.log {
            ui.label(RichText::new(line).color(theme::TEXT_DIM).size(11.5));
        }
    });
}
