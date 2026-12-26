use gpui::{ClickEvent, Context, Div, SharedString, div, prelude::*, px};
use ui_kit_gpui::inspect::{Inspect, InspectExt};
use ui_kit_gpui::menu::MenuItem;
use ui_kit_gpui::select::select_button;
use ui_kit_gpui::theme::space;
use ui_kit_gpui::widgets::{button, tip};

use crate::app::{Action, App};
use crate::flow::file::file_name;
use crate::flow::{Flow, Link};
use crate::project::Track;
use crate::theme::{self, text};

fn item(
    label: impl Into<SharedString>,
    enabled: bool,
    action: Action,
    cx: &mut Context<App>,
) -> MenuItem {
    let this = cx.weak_entity();
    MenuItem::action(label, enabled, move |window, cx| {
        this.update(cx, |app, cx| {
            app.apply(action.clone(), window, cx);
            cx.notify();
        })
        .ok();
    })
}

fn choices(app: &mut App, id: u64, cx: &mut Context<App>) -> Vec<MenuItem> {
    let files = app.list_flow_files(id);
    let Some(track) = app.project.track(id) else {
        return Vec::new();
    };
    let link = &track.flow.link;
    let mut items = vec![
        item("Plain", true, Action::SetFlow(id, Flow::default()), cx)
            .checked(matches!(link, Link::Plain)),
        item("Voice", true, Action::SetFlow(id, Flow::voice()), cx)
            .checked(matches!(link, Link::Voice { .. })),
        MenuItem::separator(),
    ];
    let linked = app.linked_file(&track.flow);
    let has_files = !files.is_empty();
    for file in files {
        let is_current = linked.as_ref() == Some(&file.path);
        let path = file.path.display().to_string();
        let choose = Action::ChooseFlowFile(id, file.path);
        let entry = item(file.name, !file.is_missing, choose, cx)
            .checked(is_current)
            .tooltip(path);
        items.push(match file.place {
            Some(place) => entry.shortcut(place),
            None => entry,
        });
    }
    if has_files {
        items.push(MenuItem::separator());
    }
    items.push(item("Import file...", true, Action::ImportFlow(id), cx));
    items
}

fn save_choices(app: &App, id: u64, cx: &mut Context<App>) -> Option<Vec<MenuItem>> {
    let path = app.linked_file(&app.project.track(id)?.flow)?;
    let apply = format!("Apply to {}", file_name(&path));
    Some(vec![
        item(apply, true, Action::ApplyFlow(id), cx).tooltip(path.display().to_string()),
        item("Save as new file...", true, Action::SaveFlowAs(id), cx),
    ])
}

fn row() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::ITEM_X))
}

fn select(app: &App, track: &Track, cx: &mut Context<App>) -> Div {
    let id = track.id;
    let select = select_button("flow", app.flow_name(&track.flow), None, true)
        .min_w_0()
        .on_click(cx.listener(move |app, e: &ClickEvent, window, cx| {
            let items = choices(app, id, cx);
            app.open_menu(e.position(), items, window, cx);
            cx.notify();
        }));
    row().child(div().flex_none().child("Flow")).child(select)
}

fn problem(app: &App, track: &Track, cx: &mut Context<App>) -> Option<Inspect> {
    let id = track.id;
    let problem = app.flow_problem(track)?;
    let choose = app.is_flow_missing(track).then(|| {
        button("choose-flow-file", "Choose file...", true)
            .flex_none()
            .on_click(cx.listener(move |app, _: &ClickEvent, window, cx| {
                app.apply(Action::ImportFlow(id), window, cx);
                cx.notify();
            }))
    });
    let problem = theme::label(problem, text::SMALL, theme::palette().danger_text)
        .flex_1()
        .min_w_0();
    let row = row().child(problem).children(choose);
    Some(row.inspect_as("flow problem"))
}

fn update(track: &Track, cx: &mut Context<App>) -> Option<Div> {
    let id = track.id;
    track.flow.outdated().then(|| {
        let update = button("update-voice", "Update to the new Voice", true)
            .when(track.flow.changes.is_some(), |button| {
                button.hoverable_tooltip(tip("Replaces the changes on this track"))
            })
            .on_click(cx.listener(move |app, _: &ClickEvent, window, cx| {
                app.apply(Action::UpdateVoice(id), window, cx);
                cx.notify();
            }));
        row().child(update)
    })
}

fn changed(app: &App, track: &Track, cx: &mut Context<App>) -> Option<Div> {
    track.flow.changes.as_ref()?;
    let id = track.id;
    let save = button("save-flow", "Save...", true).on_click(cx.listener(
        move |app, e: &ClickEvent, window, cx| {
            match save_choices(app, id, cx) {
                Some(items) => app.open_menu(e.position(), items, window, cx),
                None => app.apply(Action::SaveFlowAs(id), window, cx),
            }
            cx.notify();
        },
    ));
    let reset = button("reset-flow", "Reset", true)
        .hoverable_tooltip(tip(format!(
            "Go back to the filters of {}",
            app.flow_name(&track.flow)
        )))
        .on_click(cx.listener(move |app, _: &ClickEvent, _, cx| {
            app.reset_flow(id);
            cx.notify();
        }));
    let changed = theme::label("Changed", text::SMALL, theme::palette().text_dim);
    Some(row().child(changed).child(save).child(reset))
}

pub fn rows(app: &App, track: &Track, gap: f32, cx: &mut Context<App>) -> Div {
    div()
        .flex()
        .flex_none()
        .flex_col()
        .gap(px(gap))
        .child(select(app, track, cx))
        .children(problem(app, track, cx))
        .children(update(track, cx))
        .children(changed(app, track, cx))
}
