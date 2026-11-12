use eframe::egui::{self, Align, Layout, RichText, Sense, Ui, vec2};
use ui_kit::widgets::{glyph, icon_button, meter, primary_button, strong_text};

use crate::app::{Action, App, Dialog, Target};
use crate::encode::Format;
use crate::theme;

const METER: f32 = 90.0;

pub fn icon(ui: &mut Ui, glyph: &str, tip: &str, enabled: bool, actions: &mut Vec<Action>, action: Action) {
    if ui.add_enabled(enabled, icon_button(glyph, None)).on_hover_text(tip).clicked() {
        actions.push(action);
    }
}

pub fn title(app: &App, ui: &mut Ui, actions: &mut Vec<Action>) {
    ui.horizontal_centered(|ui| {
        ui.label(strong_text(&app.project.name, 13.5).color(theme::TEXT_STRONG));
        if app.dirty {
            ui.label(RichText::new("unsaved").color(theme::TEXT_DIM).size(11.5));
        }
        ui.add_space(12.0);
        icon(ui, glyph::FILE_PLUS, "New project   Ctrl+N", true, actions, Action::New);
        icon(ui, glyph::FOLDER_OPEN, "Open project   Ctrl+O", true, actions, Action::Open);
        icon(ui, glyph::FLOPPY_DISK, "Save project   Ctrl+S", true, actions, Action::Save);
        ui.separator();
        icon(ui, glyph::IMPORT, "Import audio files   Ctrl+I", true, actions, Action::Import);
        let any = !app.project.tracks.is_empty();
        icon(ui, glyph::EXPORT, "Export the mix   Ctrl+E", any, actions, Action::Export(Target::Mix));
        ui.separator();
        icon(ui, glyph::UNDO, "Undo   Ctrl+Z", app.can_undo(), actions, Action::Undo);
        icon(ui, glyph::REDO, "Redo   Ctrl+Y", app.can_redo(), actions, Action::Redo);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| microphone(app, ui, actions));
    });
}

pub fn recording_device(app: &App) -> Option<String> {
    let device = app.recording.as_ref()?.live.device.lock().unwrap().clone();
    (!device.is_empty()).then_some(device)
}

fn microphone(app: &App, ui: &mut Ui, actions: &mut Vec<Action>) {
    let ranked = app.settings.priority.iter().find(|m| m.enabled && app.mics.iter().any(|p| p.id == m.id));
    let (name, color) = match (recording_device(app), ranked) {
        (Some(name), _) => (name, theme::RECORD_TEXT),
        (None, Some(mic)) => (mic.name.clone(), theme::TEXT),
        (None, None) => ("No microphone".to_string(), theme::TEXT_DIM),
    };
    let text = RichText::new(format!("{}  {name}", glyph::MICROPHONE)).color(color);
    let width = (ui.available_width() - METER - 16.0).clamp(80.0, 240.0);
    let button = ui.scope(|ui| {
        ui.set_max_width(width);
        ui.add(egui::Button::new(text).truncate())
    });
    if button.inner.on_hover_text("Microphones and their order").clicked() {
        actions.push(Action::Mics);
    }
    if let Some(r) = &app.recording {
        let level = r.live.take_level();
        let (rect, _) = ui.allocate_exact_size(vec2(METER, 6.0), Sense::hover());
        let color = if level > 0.98 { theme::RECORD } else { theme::GOOD };
        ui.set_opacity(app.phase.live);
        meter(ui.painter(), rect, level.clamp(0.0, 1.0), color);
    }
}

pub fn mic_state(app: &App, mic: &crate::devices::Mic) -> (egui::Color32, &'static str) {
    let present = app.mics.iter().any(|m| m.id == mic.id);
    let in_use = recording_device(app).as_deref() == Some(mic.name.as_str());
    match (in_use, present) {
        (true, _) => (theme::RECORD_TEXT, "recording"),
        (false, true) if mic.enabled => (theme::TEXT, "connected"),
        (false, true) => (theme::TEXT_DIM, "connected"),
        (false, false) => (theme::TEXT_DIM, "not connected"),
    }
}

pub fn status(app: &App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(&app.status).color(theme::TEXT_DIM));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let n = app.project.tracks.len();
            let tracks = if n == 1 { "1 track".to_string() } else { format!("{n} tracks") };
            let text = format!("{tracks}, {}", theme::clock(app.project.end()));
            ui.label(RichText::new(text).color(theme::TEXT_DIM));
        });
    });
}

fn mics(app: &App, ui: &mut Ui, actions: &mut Vec<Action>) {
    let note = "Recording uses the first connected microphone in this order and moves down the list if it disconnects.";
    ui.label(RichText::new(note).color(theme::TEXT_DIM));
    ui.add_space(10.0);
    let count = app.settings.priority.len();
    if count == 0 {
        ui.label(RichText::new("No microphones found yet.").color(theme::TEXT_DIM));
    }
    for (i, mic) in app.settings.priority.iter().enumerate() {
        ui.horizontal(|ui| {
            let mut enabled = mic.enabled;
            if ui.checkbox(&mut enabled, "").on_hover_text("Use this microphone").changed() {
                actions.push(Action::ToggleMic(i));
            }
            let (color, state) = mic_state(app, mic);
            ui.vertical(|ui| {
                ui.set_width(330.0);
                ui.add(egui::Label::new(RichText::new(format!("{}. {}", i + 1, mic.name)).color(color)).truncate());
                ui.label(RichText::new(state).color(theme::TEXT_DIM).size(11.5));
            });
            icon(ui, glyph::CARET_UP, "Higher priority", i > 0, actions, Action::MoveMic(i, -1));
            icon(ui, glyph::CARET_DOWN, "Lower priority", i + 1 < count, actions, Action::MoveMic(i, 1));
        });
    }
}

fn name_field(ui: &mut Ui, name: &mut String) -> bool {
    let edit = ui.text_edit_singleline(name);
    if !edit.has_focus() && !edit.lost_focus() {
        edit.request_focus();
    }
    edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
}

pub fn dialogs(app: &mut App, ctx: &egui::Context, actions: &mut Vec<Action>) {
    let Some(dialog) = app.dialog.take() else { return };
    let mut dialog = dialog;
    let mut close = false;
    let modal = egui::Modal::new(egui::Id::unique("dialog")).show(ctx, |ui| {
        ui.set_width(if matches!(dialog, Dialog::Mics) { 460.0 } else { 420.0 });
        let title = match &dialog {
            Dialog::Rename(..) => "Rename track",
            Dialog::NewGroup(_) => "New group",
            Dialog::Export(Target::Mix, _) => "Export the mix",
            Dialog::Export(Target::Track(_), _) => "Export track",
            Dialog::Discard(_) => "Discard unsaved changes?",
            Dialog::Mics => "Microphones",
        };
        ui.label(strong_text(title, 20.0).color(theme::TEXT_STRONG));
        ui.add_space(8.0);
        let confirmed = match &mut dialog {
            Dialog::Rename(_, name) | Dialog::NewGroup(name) => name_field(ui, name),
            Dialog::Export(target, format) => {
                let note = match target {
                    Target::Mix => "Audible tracks are mixed at their positions with all modifications applied. Sources stay untouched.",
                    Target::Track(_) => "The track's modifications are applied. The source file stays untouched.",
                };
                ui.label(RichText::new(note).color(theme::TEXT_DIM));
                ui.add_space(8.0);
                for f in Format::ALL {
                    ui.radio_value(format, f, f.label());
                }
                false
            }
            Dialog::Discard(_) => {
                let note = "Edits since the last save will be lost. Recorded files stay on disk.";
                ui.label(RichText::new(note).color(theme::TEXT_DIM));
                false
            }
            Dialog::Mics => {
                mics(app, ui, actions);
                false
            }
        };
        let label = match &dialog {
            Dialog::Rename(..) => Some("Rename"),
            Dialog::NewGroup(_) => Some("Add group"),
            Dialog::Export(..) => Some("Choose file..."),
            Dialog::Discard(_) => Some("Discard changes"),
            Dialog::Mics => None,
        };
        ui.add_space(14.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(label) = label {
                if ui.add(primary_button(label, theme::SIGNAL, theme::CANVAS)).clicked() || confirmed {
                    actions.push(match &dialog {
                        Dialog::Rename(id, name) => Action::RenameTrack(*id, name.trim().to_string()),
                        Dialog::NewGroup(name) => Action::AddGroup(name.trim().to_string()),
                        Dialog::Export(target, format) => Action::ExportAs(*target, *format),
                        Dialog::Discard(next) => Action::Go(*next),
                        Dialog::Mics => unreachable!(),
                    });
                    close = true;
                }
                if ui.button("Cancel").clicked() {
                    close = true;
                }
            } else if ui.button("Close").clicked() {
                close = true;
            }
        });
    });
    if !close && !modal.should_close() {
        app.dialog = Some(dialog);
    }
}
