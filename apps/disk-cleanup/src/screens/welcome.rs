use gpui::{
    AnyElement, Context, KeyDownEvent, MouseMoveEvent, Window, div, prelude::*, px, relative,
};

use super::drive_card::{drive_card, drive_letter};
use super::{SCREEN_MIN_TOP, centred_frame, hover_focus, sync_item_focus};
use crate::app::DiskView;
use crate::state::FOCUS_TIME;
use crate::theme::{self, layout, text};
use ui_kit_gpui::focus::app_owned;
use ui_kit_gpui::icons;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::Tween;
use ui_kit_gpui::widgets::{button, labelled};

fn on_tab(
    this: &mut DiskView,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<DiskView>,
) {
    if event.keystroke.key != "tab" || this.state.keys_blocked() {
        return;
    }
    let count = this.state.drives.len() + 1;
    let focus = this.state.welcome_focus.min(count - 1);
    let backwards = event.keystroke.modifiers.shift;
    if (backwards && focus == 0) || (!backwards && focus + 1 == count) {
        window.focus(&this.quick_fixes.toggle, cx);
        cx.stop_propagation();
        return;
    }
    this.state.welcome_focus = if backwards {
        (focus + count - 1) % count
    } else {
        (focus + 1) % count
    };
    cx.stop_propagation();
    cx.notify();
}

pub fn welcome(view: &mut DiskView, window: &mut Window, cx: &mut Context<DiskView>) -> AnyElement {
    let now = view.now();
    let item_count = view.state.drives.len() + 1;
    if view.screens.items.len() != item_count {
        view.screens.items = (0..item_count).map(|_| cx.focus_handle()).collect();
    }
    sync_item_focus(view, window, cx);
    let focus = view.state.welcome_focus;
    let drives = &view.state.drives;
    let ui = &mut view.screens;
    ui.arrows.resize(drives.len(), Tween::new(0.0, FOCUS_TIME));
    let mut moving = false;
    for (i, arrow) in ui.arrows.iter_mut().enumerate() {
        arrow.set(if i == focus { 1.0 } else { 0.0 }, now);
        moving |= arrow.moving(now);
    }
    if moving {
        window.request_animation_frame();
    }
    if ui.shown_focus.is_some_and(|f| f != focus) {
        ui.scroll.scroll_to_item(focus + 1);
    }
    ui.shown_focus = Some(focus);
    let (width, top) = centred_frame(window, layout::WELCOME_TOP);

    let header = div()
        .w(px(width))
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .mb(px(22.0))
        .child(
            div()
                .text_size(px(text::SCREEN_TITLE))
                .line_height(relative(1.25))
                .font_weight(theme::STRONG)
                .text_color(theme::palette().text_strong)
                .child("Choose a drive to scan"),
        )
        .child(
            div()
                .text_color(theme::palette().text_dim)
                .child("Scanning only reads the disk. Nothing is removed until you confirm it."),
        );

    let mut list = div()
        .id("welcome")
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .pt(px(top))
        .pb(px(SCREEN_MIN_TOP))
        .overflow_y_scroll()
        .track_scroll(&ui.scroll)
        .child(header);

    for (i, drive) in drives.iter().enumerate() {
        let arrow = ui.arrows[i].value(now) as f32;
        let card = drive_card(i, drive, i == focus, arrow, width, cx).track_focus(&ui.items[i]);
        list = list.child(card.inspect_as(format!("drive card {}", drive_letter(drive))));
    }

    let folder_index = drives.len();
    let folder_focused = focus == folder_index;
    let mut folder = app_owned(
        labelled(
            button("choose-folder", "Choose a folder…", true),
            "Choose a folder…",
        ),
        &ui.items[folder_index],
    )
    .on_mouse_move(
        cx.listener(move |this, _: &MouseMoveEvent, _, cx| hover_focus(this, folder_index, cx)),
    )
    .on_click(cx.listener(|this, _, _, cx| this.pick_folder(cx)));
    if folder_focused {
        folder = folder.border_color(theme::palette().line_strong);
    }
    let mut folder_row = div()
        .w(px(width))
        .flex_none()
        .flex()
        .items_center()
        .mt(px(10.0))
        .child(folder);
    if folder_focused {
        folder_row = folder_row.child(
            div()
                .ml(px(8.0))
                .child(icons::enter_arrow(theme::palette().text_strong)),
        );
    }

    div()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .on_key_down(
            cx.listener(|this, event: &KeyDownEvent, window, cx| on_tab(this, event, window, cx)),
        )
        .child(list.child(folder_row).inspect_as("welcome list"))
        .into_any_element()
}
