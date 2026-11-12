use eframe::egui::{self, DragValue, RichText, Ui};
use ui_kit::widgets::{glyph, icon_button, strong_text};

use crate::app::{Action, App, Target};
use crate::edit::Span;
use crate::project::Modification;
use crate::theme;

fn seconds(ui: &mut Ui, value: &mut f64, max: f64) -> egui::Response {
    ui.add(
        DragValue::new(value)
            .range(0.0..=max)
            .speed(0.01)
            .max_decimals(3)
            .custom_formatter(|v, _| theme::clock(v)),
    )
}

pub fn panel(app: &mut App, ui: &mut Ui, actions: &mut Vec<Action>) {
    let Some(track) = app.track().cloned() else {
        ui.label(strong_text("Modifications", 14.5).color(theme::TEXT_STRONG));
        let hint = "Select a track to see the modifications applied to it.";
        ui.label(RichText::new(hint).color(theme::TEXT_DIM));
        return;
    };
    let rate = track.rate.max(1) as f64;
    let length = track.frames as f64 / rate;

    ui.label(strong_text(&track.name, 20.0).color(theme::TEXT_STRONG));
    let mut about = format!("{} of {}", theme::clock(track.seconds()), theme::clock(length));
    if !track.notes.is_empty() {
        about = format!("{about}  ·  {}", track.notes);
    }
    ui.label(RichText::new(about).color(theme::TEXT_DIM));
    let path = app.project.resolve(&track.source);
    ui.add(egui::Label::new(RichText::new(path.display().to_string()).color(theme::TEXT_DIM).size(11.5)).truncate())
        .on_hover_text(path.display().to_string());
    ui.add_space(12.0);

    let mut offset = track.offset;
    ui.horizontal(|ui| {
        ui.label("Starts at");
        if seconds(ui, &mut offset, 86_400.0).changed() {
            app.begin_edit();
            if let Some(t) = app.project.track_mut(track.id) {
                t.offset = offset;
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(icon_button(glyph::EXPORT, None)).on_hover_text("Export this track").clicked() {
                actions.push(Action::Export(Target::Track(track.id)));
            }
        });
    });
    ui.add_space(12.0);
    ui.separator();
    ui.add_space(8.0);

    ui.horizontal(|ui| {
        ui.label(strong_text("Modifications", 14.5).color(theme::TEXT_STRONG));
        ui.label(RichText::new(track.mods.len().to_string()).color(theme::TEXT_DIM).size(11.5));
    });
    if track.mods.is_empty() {
        let hint = "None. Drag across the track to select a range, then press Del to cut it or Ctrl+T to keep only it. The source file is never changed.";
        ui.label(RichText::new(hint).color(theme::TEXT_DIM));
        return;
    }
    ui.label(RichText::new("Times are positions in the source file.").color(theme::TEXT_DIM).size(11.5));
    ui.add_space(6.0);
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        for (i, m) in track.mods.iter().enumerate() {
            let (sym, label) = match m {
                Modification::Cut { .. } => (glyph::SCISSORS, "Cut"),
                Modification::Trim { .. } => (glyph::CROP, "Keep only"),
            };
            let range = m.range();
            let (mut a, mut b) = (range.start as f64 / rate, range.end as f64 / rate);
            egui::Frame::new()
                .fill(theme::RAISED)
                .corner_radius(5)
                .inner_margin(egui::Margin { left: 10, right: 0, top: 6, bottom: 6 })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(sym).size(ui_kit::widgets::ICON_SIZE).color(theme::SIGNAL));
                        ui.label(label);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let remove = ui.add(icon_button(glyph::X, Some(theme::TEXT_DIM)));
                            if remove.on_hover_text("Remove this modification").clicked() {
                                actions.push(Action::RemoveMod(track.id, i));
                            }
                        });
                    });
                    ui.horizontal(|ui| {
                        let from = seconds(ui, &mut a, length);
                        ui.label(RichText::new("to").color(theme::TEXT_DIM));
                        let to = seconds(ui, &mut b, length);
                        if from.changed() || to.changed() {
                            app.begin_edit();
                            let span = Span { start: (a.min(b) * rate) as u64, end: (a.max(b) * rate) as u64 };
                            if let Some(t) = app.project.track_mut(track.id) {
                                t.mods[i].set_range(span);
                            }
                        }
                    });
                });
            ui.add_space(4.0);
        }
    });
}
