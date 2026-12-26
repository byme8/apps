use gpui::{ClickEvent, Context, Div, div, prelude::*, px};
use ui_kit_gpui::menu::MenuItem;
use ui_kit_gpui::widgets::{Segment, button, segmented};

use crate::app::App;
use crate::flow::built_in::every_kind;
use crate::project::Track;
use crate::theme;
use crate::ui_filter_cards::list;
use crate::ui_flow_row;

const SECTION_GAP: f32 = 12.0;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Tab {
    #[default]
    Cuts,
    Filters,
}

const TABS: [Tab; 2] = [Tab::Cuts, Tab::Filters];

pub fn tabs(app: &App, track: &Track, cx: &mut Context<App>) -> Div {
    let this = cx.weak_entity();
    let active = TABS.iter().position(|t| *t == app.tab).unwrap_or(0);
    let items = [
        Segment::new(format!("Cuts {}", track.mods.len())),
        Segment::new(format!("Filters {}", app.filters_of(track).len())),
    ];
    div()
        .flex()
        .flex_none()
        .my(px(SECTION_GAP))
        .child(segmented("side-tab", items, active, move |i, _, cx| {
            this.update(cx, |app, cx| {
                app.tab = TABS[i];
                cx.notify();
            })
            .ok();
        }))
}

fn add_filter(id: u64, cx: &mut Context<App>) -> Div {
    let add = button("add-filter", "Add filter", true).on_click(cx.listener(
        move |app, e: &ClickEvent, window, cx| {
            let items = every_kind()
                .into_iter()
                .map(|kind| {
                    let this = cx.weak_entity();
                    MenuItem::action(kind.name(), true, move |_, cx| {
                        this.update(cx, |app, cx| {
                            app.add_filter(id, kind.clone());
                            cx.notify();
                        })
                        .ok();
                    })
                })
                .collect();
            app.open_menu(e.position(), items, window, cx);
            cx.notify();
        },
    ));
    div().flex().flex_none().child(add)
}

pub fn view(app: &App, track: &Track, cx: &mut Context<App>) -> Div {
    let body = if !app.filters_of(track).is_empty() {
        list(app, track, cx).into_any_element()
    } else if app.flow_problem(track).is_some() {
        theme::dim("Plays the recording as it is until the file works again.").into_any_element()
    } else {
        theme::dim("Plays and exports the recording as it is.").into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap(px(SECTION_GAP))
        .child(ui_flow_row::rows(app, track, SECTION_GAP, cx))
        .child(body)
        .child(add_filter(track.id, cx))
}
