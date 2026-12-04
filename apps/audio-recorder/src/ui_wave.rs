use gpui::{
    AnyElement, Context, MouseButton, MouseDownEvent, Role, ScrollEvent, Window, canvas, div,
    prelude::*, px, relative,
};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::space;

use crate::app::App;
use crate::project::Track;
use crate::theme::{self, text};
use crate::ui_axis;
use crate::ui_lane::lane;
use crate::ui_nav::{self, BAR, RULER, clamp_view, wave_width};

pub const HEADER: f32 = 180.0;
pub const INSET: f32 = 10.0;
pub const LANE: f32 = 96.0;
pub const GAP: f32 = 2.0;
const GROUP: f32 = 26.0;
const SIDE_ESTIMATE: f32 = 300.0;
const EMPTY_DROP: f32 = 0.3;

pub fn view(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let width = wave_width(app, f32::from(window.viewport_size().width) - SIDE_ESTIMATE);
    if app.view.fit {
        app.view.per_px = (app.project.end().max(1.0) * 1.05) / width;
        app.view.start = 0.0;
    }
    clamp_view(app);
    let area = app.ui.area.clone();
    let measure = canvas(
        move |bounds, window, _| {
            if area.get() != bounds {
                area.set(bounds);
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_full();

    if app.project.tracks.is_empty() {
        let hint = "Press R to record, or import MP3, OGG, FLAC or WAV files. Imported files are referenced, never changed.";
        return div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .px(px(space::DIALOG_PAD))
            .child(measure)
            .child(div().flex_none().h(relative(EMPTY_DROP)))
            .child(theme::strong(
                "No tracks yet",
                text::HEADING,
                theme::palette().text_strong,
            ))
            .child(theme::dim(hint).text_center())
            .inspect_as("empty state")
            .into_any_element();
    }

    let lanes = lanes(app, cx);
    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .child(measure)
        .child(ui_axis::ruler(app, cx))
        .child(lanes)
        .child(ui_axis::scrollbar(app, cx))
        .children(ui_axis::guide(app))
        .on_scroll(cx.listener(|app, e: &ScrollEvent, _, cx| {
            if ui_nav::wheel(app, e) {
                cx.stop_propagation();
                cx.notify();
            }
        }))
        .on_mouse_down(
            MouseButton::Middle,
            cx.listener(|app, e: &MouseDownEvent, _, cx| {
                app.ui.gesture = Some(crate::ui_gesture::Gesture::Pan {
                    last: f32::from(e.position.x),
                });
                cx.notify();
            }),
        )
        .into_any_element()
}

fn lanes(app: &mut App, cx: &mut Context<App>) -> AnyElement {
    let groups = app.project.group_names();
    let tracks = app.project.tracks.clone();
    let viewport = f32::from(app.ui.area.get().size.height) - RULER - BAR;
    let mut rows = Vec::new();
    let mut y = 0.0;
    let mut reveal = None;
    for group in &groups {
        let members: Vec<&Track> = tracks.iter().filter(|t| &t.group == group).collect();
        rows.push(group_row(group, members.len(), cx));
        y += GROUP;
        for track in members {
            if app.reveal_take && app.fresh_takes.last() == Some(&track.id) {
                reveal = Some(y + (LANE + GAP) / 2.0);
            }
            rows.push(lane(app, track, cx));
            y += LANE + GAP;
        }
    }
    let max_scroll = (y - viewport).max(0.0);
    if let Some(center) = reveal
        && viewport > 0.0
    {
        app.ui.scroll_y = center - viewport / 2.0;
        app.reveal_take = false;
    }
    app.ui.scroll_y = app.ui.scroll_y.clamp(0.0, max_scroll);
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(-app.ui.scroll_y))
                .flex()
                .flex_col()
                .children(rows),
        )
        .inspect_as("lanes")
        .into_any_element()
}

fn group_row(name: &str, count: usize, cx: &mut Context<App>) -> AnyElement {
    let tracks = if count == 1 {
        "1 track".to_string()
    } else {
        format!("{count} tracks")
    };
    div()
        .id(gpui::SharedString::from(format!("group-{name}")))
        .role(Role::Group)
        .aria_label(format!("Group {name}"))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(GROUP))
        .px(px(INSET))
        .bg(theme::palette().panel)
        .border_b_1()
        .border_color(theme::palette().line)
        .whitespace_nowrap()
        .child(theme::strong(
            name.to_owned(),
            text::BODY,
            theme::palette().text_strong,
        ))
        .child(theme::label(tracks, text::SMALL, theme::palette().text_dim))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|app, e: &MouseDownEvent, window, cx| {
                let items = crate::ui_side::group_menu(cx);
                app.open_menu(e.position, items, window, cx);
                cx.notify();
            }),
        )
        .into_any_element()
}
