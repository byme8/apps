use eframe::egui::Ui;

use crate::app::{Action, App, Target};

fn item(ui: &mut Ui, label: &str, action: Action, actions: &mut Vec<Action>) {
    if ui.button(label).clicked() {
        actions.push(action);
        ui.close();
    }
}

pub fn track_menu(app: &App, ui: &mut Ui, id: u64, group: &str, actions: &mut Vec<Action>) {
    item(ui, "Rename...", Action::BeginRename(id), actions);
    ui.menu_button("Move to group", |ui| {
        for g in app.project.groups.iter().filter(|g| *g != group) {
            item(ui, g, Action::MoveTrack(id, g.clone()), actions);
        }
        item(ui, "New group...", Action::BeginGroup, actions);
    });
    item(ui, "Export track...", Action::Export(Target::Track(id)), actions);
    item(ui, "Show in Explorer", Action::Reveal(id), actions);
    item(ui, "Remove from project", Action::RemoveTrack(id), actions);
}

pub fn group_menu(ui: &mut Ui, actions: &mut Vec<Action>) {
    item(ui, "New group...", Action::BeginGroup, actions);
}
