use std::f32::consts::TAU;
use std::sync::atomic::Ordering;

use gpui::{AnyElement, Context, PathBuilder, Window, canvas, div, point, prelude::*, px};

use super::{STATUS_HEIGHT, sync_item_focus};
use crate::app::{Action, DiskView};
use crate::ops::{format_count, format_size};
use crate::theme::{self, layout, space};
use ui_kit_gpui::chrome;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::widgets::{labelled, meter};

const SPINNER_SIZE: f32 = 14.0;

fn plural(n: usize) -> &'static str {
    if n == 1 { "item" } else { "items" }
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
                let at = point(
                    center.x + px(radius * a.cos()),
                    center.y + px(radius * a.sin()),
                );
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

pub fn status_bar(
    view: &mut DiskView,
    window: &mut Window,
    cx: &mut Context<DiskView>,
) -> AnyElement {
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
            .child(div().text_color(theme::palette().text).child(format!(
                "Scanning… {} files, {}",
                format_count(p.files.load(Ordering::Relaxed)),
                format_size(p.bytes.load(Ordering::Relaxed))
            )))
            .child(
                labelled(
                    div()
                        .id("status-cancel-scan")
                        .debug_selector(|| "status-cancel-scan".into())
                        .flex_none()
                        .whitespace_nowrap()
                        .cursor_pointer()
                        .text_color(theme::palette().text_dim)
                        .hover(|st| st.text_color(theme::palette().text))
                        .child("Cancel"),
                    "Cancel",
                )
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
        left = left.child(
            div()
                .text_color(theme::palette().text)
                .debug_selector(|| "delete progress".into())
                .child(format!(
                    "Deleted {} of {} · {} of {} {}",
                    format_size(bytes),
                    format_size(p.total_bytes),
                    format_count(p.done as u64),
                    format_count(p.total as u64),
                    plural(p.total),
                )),
        );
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
        .gap(px(chrome::STATUS_GAP));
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
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .text_color(theme::palette().danger_text)
                    .hover(|st| st.text_color(theme::palette().text_strong))
                    .child(label.clone()),
                label,
            )
            .on_click(cx.listener(|this, _, _, cx| this.dispatch(Action::ShowErrors(true), cx))),
        );
    }

    chrome::status_bar()
        .min_h(px(STATUS_HEIGHT))
        .child(left)
        .child(right)
        .inspect_as("status bar")
        .into_any_element()
}
