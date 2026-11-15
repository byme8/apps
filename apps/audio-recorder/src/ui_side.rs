use gpui::{Context, WeakEntity};
use ui_kit_gpui::menu::MenuItem;

use crate::app::{Action, App, Target};

fn item(label: impl Into<gpui::SharedString>, action: Action, this: &WeakEntity<App>) -> MenuItem {
    let this = this.clone();
    MenuItem::action(label, true, move |window, cx| {
        this.update(cx, |app, cx| {
            app.apply(action.clone(), window, cx);
            cx.notify();
        })
        .ok();
    })
}

pub fn track_menu(app: &App, id: u64, group: &str, cx: &mut Context<App>) -> Vec<MenuItem> {
    let this = cx.weak_entity();
    let mut groups: Vec<MenuItem> = app
        .project
        .groups
        .iter()
        .filter(|g| *g != group)
        .map(|g| item(g.clone(), Action::MoveTrack(id, g.clone()), &this))
        .collect();
    groups.push(item("New group...", Action::BeginGroup, &this));
    vec![
        item("Rename...", Action::BeginRename(id), &this),
        MenuItem::submenu("Move to group", true, groups),
        item("Export track...", Action::Export(Target::Track(id)), &this),
        item("Show in Explorer", Action::Reveal(id), &this),
        item("Remove from project", Action::RemoveTrack(id), &this),
    ]
}

pub fn group_menu(cx: &mut Context<App>) -> Vec<MenuItem> {
    vec![item("New group...", Action::BeginGroup, &cx.weak_entity())]
}
