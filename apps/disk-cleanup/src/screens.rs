use std::f32::consts::TAU;
use std::sync::atomic::Ordering;

use gpui::{
    AnyElement, Context, FocusHandle, KeyDownEvent, MouseMoveEvent, PathBuilder, ScrollHandle, Window,
    canvas, div, point, prelude::*, px, relative,
};

use crate::app::{Action, DiskView};
use ui_kit_gpui::icons;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::Tween;
use ui_kit_gpui::focus::app_owned;
use ui_kit_gpui::widgets::{big_value, button, labelled, meter};
use crate::ops::{DriveInfo, format_count, format_size};
use crate::state::FOCUS_TIME;
use crate::theme::{self, layout, radius, space, text};

const STATUS_HEIGHT: f32 = space::CONTROL_HEIGHT + 2.0 * layout::STATUS_PAD_Y;
const SCREEN_EDGE: f32 = 48.0;
const SCREEN_MIN_TOP: f32 = 24.0;
const SPINNER_SIZE: f32 = 14.0;

#[derive(Default)]
pub struct ScreensUi {
    arrows: Vec<Tween>,
    scroll: ScrollHandle,
    shown_focus: Option<usize>,
    items: Vec<FocusHandle>,
}

fn sync_item_focus(view: &mut DiskView, window: &mut Window, cx: &mut Context<DiskView>) {
    let on_welcome = view.state.current_screen() == crate::state::Screen::Welcome;
    let item_focused = view.screens.items.iter().position(|h| h.is_focused(window));
    let target = if on_welcome {
        let want = view.state.welcome_focus;
        if item_focused == Some(want) || !(item_focused.is_some() || view.focus.is_focused(window)) {
            return;
        }
        view.screens.items.get(want).cloned()
    } else if item_focused.is_some() {
        Some(view.focus.clone())
    } else {
        return;
    };
    if let Some(handle) = target {
        cx.defer_in(window, move |_, window, cx| window.focus(&handle, cx));
    }
}

fn hover_focus(this: &mut DiskView, index: usize, cx: &mut Context<DiskView>) {
    if this.state.welcome_focus != index && !this.state.keys_blocked() {
        this.state.welcome_focus = index;
        this.screens.shown_focus = Some(index);
        cx.notify();
    }
}

fn on_tab(this: &mut DiskView, event: &KeyDownEvent, cx: &mut Context<DiskView>) {
    if event.keystroke.key != "tab" || this.state.keys_blocked() {
        return;
    }
    let count = this.state.drives.len() + 1;
    let focus = this.state.welcome_focus.min(count - 1);
    this.state.welcome_focus = if event.keystroke.modifiers.shift {
        (focus + count - 1) % count
    } else {
        (focus + 1) % count
    };
    cx.stop_propagation();
    cx.notify();
}

fn centred_frame(window: &Window, top_share: f32) -> (f32, f32) {
    let viewport = window.viewport_size();
    let width = layout::SCREEN_WIDTH.min(f32::from(viewport.width) - SCREEN_EDGE);
    let body = f32::from(viewport.height) - layout::TITLE_HEIGHT - STATUS_HEIGHT;
    (width.max(0.0), (body * top_share).max(SCREEN_MIN_TOP))
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "item" } else { "items" }
}

fn drive_letter(drive: &DriveInfo) -> String {
    drive
        .mount
        .display()
        .to_string()
        .trim_end_matches('\\')
        .to_owned()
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
    ui.arrows
        .resize(drives.len(), Tween::new(0.0, FOCUS_TIME));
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
        labelled(button("choose-folder", "Choose a folder…", true), "Choose a folder…"),
        &ui.items[folder_index],
    )
    .on_mouse_move(cx.listener(move |this, _: &MouseMoveEvent, _, cx| {
            hover_focus(this, folder_index, cx)
        }))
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
        folder_row = folder_row.child(div().ml(px(8.0)).child(icons::enter_arrow(theme::palette().text_strong)));
    }

    div()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| on_tab(this, event, cx)))
        .child(list.child(folder_row).inspect_as("welcome list"))
        .into_any_element()
}

fn drive_card(
    index: usize,
    drive: &DriveInfo,
    focused: bool,
    arrow: f32,
    width: f32,
    cx: &mut Context<DiskView>,
) -> gpui::Stateful<gpui::Div> {
    let used = drive.total.saturating_sub(drive.available);
    let frac = if drive.total > 0 {
        used as f32 / drive.total as f32
    } else {
        0.0
    };
    let letter = drive_letter(drive);
    let free = format!("{} free", format_size(drive.available));
    let usage = format!("{} used of {}", format_size(used), format_size(drive.total));
    let name = if drive.label.is_empty() {
        format!("{letter}, {free}")
    } else {
        format!("{letter} {}, {free}", drive.label)
    };
    let strength = if focused {
        theme::drive_focused()
    } else {
        theme::drive_rest()
    };
    let edge = if focused { theme::palette().line_strong } else { theme::palette().line };
    let mount = drive.mount.clone();

    let mut fill = div()
        .absolute()
        .left_0()
        .top_0()
        .h_full()
        .w(relative(frac))
        .rounded_l(px(radius::CARD))
        .bg(theme::tint(theme::palette().accent, strength));
    if frac >= 0.99 {
        fill = fill.rounded_r(px(radius::CARD));
    }

    let left = div()
        .absolute()
        .left(px(20.0))
        .top_0()
        .h_full()
        .flex()
        .items_center()
        .gap(px(14.0))
        .whitespace_nowrap()
        .child(
            div()
                .text_size(px(26.0))
                .font_weight(theme::STRONG)
                .text_color(theme::palette().text_strong)
                .child(letter),
        )
        .child(div().text_color(theme::palette().text_dim).child(drive.label.clone()));

    let right = div()
        .absolute()
        .right(px(layout::DRIVE_ARROW_SLOT))
        .top_0()
        .h_full()
        .flex()
        .flex_col()
        .items_end()
        .justify_center()
        .gap(px(2.0))
        .whitespace_nowrap()
        .child(
            div()
                .text_size(px(15.0))
                .font_weight(theme::STRONG)
                .text_color(theme::palette().text_strong)
                .child(free),
        )
        .child(
            div()
                .text_size(px(12.0))
                .text_color(theme::palette().text_dim)
                .child(usage),
        );

    let mut card = labelled(div().id(("drive", index)), name)
        .relative()
        .flex_none()
        .w(px(width))
        .h(px(layout::DRIVE_CARD_HEIGHT))
        .rounded(px(radius::CARD))
        .bg(theme::palette().panel)
        .cursor_pointer()
        .child(fill)
        .child(left)
        .child(right)
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(px(radius::CARD))
                .border_1()
                .border_color(edge),
        )
        .on_mouse_move(cx.listener(move |this, _: &MouseMoveEvent, _, cx| {
            hover_focus(this, index, cx)
        }))
        .on_click(cx.listener(move |this, _, _, cx| this.scan(mount.clone(), cx)));
    if arrow > 0.0 {
        let half = icons::ICON_BOX / 2.0;
        card = card.child(
            div()
                .absolute()
                .right(px(22.0 - half + 4.0 * (1.0 - arrow)))
                .top(px(layout::DRIVE_CARD_HEIGHT / 2.0 - half))
                .child(icons::enter_arrow(theme::tint(theme::palette().text_strong, arrow))),
        );
    }
    card
}

pub fn scanning(view: &mut DiskView, window: &mut Window, cx: &mut Context<DiskView>) -> AnyElement {
    let Some(job) = &view.state.scan else {
        return div().into_any_element();
    };
    let p = &job.progress;
    let (width, top) = centred_frame(window, layout::SCANNING_TOP);
    let current = p
        .current
        .try_lock()
        .map(|c| c.display().to_string())
        .unwrap_or_default();
    let column = div()
        .w(px(width))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_color(theme::palette().text_dim)
                .truncate()
                .child(format!("Scanning {}", job.path.display())),
        )
        .child(big_value(
            &format_size(p.bytes.load(Ordering::Relaxed)),
            64.0,
            26.0,
        ))
        .child(format!(
            "{} files in {} folders, {:.0} s so far",
            format_count(p.files.load(Ordering::Relaxed)),
            format_count(p.dirs.load(Ordering::Relaxed)),
            job.started.elapsed().as_secs_f32()
        ))
        .child(
            div()
                .min_h(px(15.0))
                .text_size(px(text::SMALL))
                .text_color(theme::palette().text_dim)
                .truncate()
                .child(current),
        )
        .child(
            div().mt(px(16.0)).flex().child(
                labelled(button("cancel-scan", "Cancel scan", true), "Cancel scan")
                    .on_click(cx.listener(|this, _, _, cx| this.dispatch(Action::CancelScan, cx))),
            ),
        );
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .items_center()
        .pt(px(top))
        .child(column.inspect_as("scanning column"))
        .into_any_element()
}

fn spinner(now: f64) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let center = bounds.center();
            let radius = SPINNER_SIZE / 2.0 - 1.0;
            let start = (now as f32 * TAU) % TAU;
            let sweep = 240f32.to_radians() * (now as f32).sin();
            let steps = 24;
            let mut path = PathBuilder::stroke(px(2.0));
            for i in 0..=steps {
                let a = start + sweep * i as f32 / steps as f32;
                let at = point(center.x + px(radius * a.cos()), center.y + px(radius * a.sin()));
                if i == 0 {
                    path.move_to(at);
                } else {
                    path.line_to(at);
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, theme::palette().text);
            }
        },
    )
    .size(px(SPINNER_SIZE))
    .flex_none()
}

pub fn status_bar(view: &mut DiskView, window: &mut Window, cx: &mut Context<DiskView>) -> AnyElement {
    if view.state.current_screen() != crate::state::Screen::Welcome {
        sync_item_focus(view, window, cx);
    }
    let s = &view.state;
    let now = view.now();
    let result_alpha = s.result_alpha();

    let mut left = div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(px(space::ITEM_X))
        .overflow_hidden();
    if let (Some(job), Some(_)) = (&s.scan, &s.tree) {
        window.request_animation_frame();
        let p = &job.progress;
        left = left
            .child(spinner(now))
            .child(div().whitespace_nowrap().child(format!(
                "Scanning… {} files, {}",
                format_count(p.files.load(Ordering::Relaxed)),
                format_size(p.bytes.load(Ordering::Relaxed))
            )))
            .child(
                labelled(button("status-cancel-scan", "Cancel", true), "Cancel")
                    .on_click(cx.listener(|this, _, _, cx| this.dispatch(Action::CancelScan, cx))),
            );
    } else if s.scan.is_some() {
    } else if let (Some(view), Some(opacity)) = (&s.delete_view, s.progress_opacity()) {
        let p = view.progress;
        let (fraction, bytes) = view.shown(now);
        left = left.gap(px(12.0)).opacity(opacity).child(
            div()
                .flex_none()
                .w(px(layout::DELETE_BAR_WIDTH))
                .child(meter(fraction, theme::palette().success)),
        );
        left = left.child(div().whitespace_nowrap().debug_selector(|| "delete progress".into()).child(format!(
            "Deleted {} of {} · {} of {} {}",
            format_size(bytes),
            format_size(p.total_bytes),
            format_count(p.done as u64),
            format_count(p.total as u64),
            plural(p.total),
        )));
    } else {
        left = left.child(
            div()
                .truncate()
                .text_color(theme::tint(theme::palette().text_dim, result_alpha))
                .child(s.status.clone()),
        );
    }

    let mut right = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(layout::STATUS_SPACING))
        .whitespace_nowrap();
    if s.freed > 0 && result_alpha > 0.0 {
        right = right.child(
            div()
                .debug_selector(|| "freed".into())
                .text_color(theme::tint(theme::palette().success, result_alpha))
                .child(format!("Freed {}", format_size(s.freed))),
        );
    }
    if let Some(tree) = &s.tree {
        let root = tree.get(tree.root);
        right = right.child(div().text_color(theme::palette().text_dim).child(format!(
            "{} in {} files, {} folders{}",
            format_size(root.size),
            format_count(root.files),
            format_count(root.dirs),
            if s.scan_cancelled { " (partial)" } else { "" }
        )));
    }
    if !s.errors.is_empty() {
        let n = s.errors.len();
        let label = format!("{n} error{}", if n == 1 { "" } else { "s" });
        right = right.child(
            labelled(
                div()
                    .id("status-errors")
                    .debug_selector(|| "status errors".into())
                    .flex_none()
                    .py(px(space::BUTTON_PAD_Y))
                    .text_size(px(text::BODY))
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .text_color(theme::palette().danger)
                    .hover(|st| st.text_color(theme::palette().danger_text))
                    .child(label.clone()),
                label,
            )
                .on_click(cx.listener(|this, _, _, cx| this.dispatch(Action::ShowErrors(true), cx))),
        );
    }

    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(layout::STATUS_SPACING))
        .h(px(STATUS_HEIGHT))
        .px(px(layout::STATUS_PAD_X))
        .py(px(layout::STATUS_PAD_Y))
        .bg(theme::palette().panel)
        .border_t_1()
        .border_color(theme::palette().line)
        .child(left)
        .child(right)
        .inspect_as("status bar")
        .into_any_element()
}
