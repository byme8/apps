use std::sync::atomic::Ordering;

use gpui::{AnyElement, Context, Window, div, prelude::*, px};

use super::centred_frame;
use crate::app::{Action, DiskView};
use crate::ops::{format_count, format_size};
use crate::theme::{self, layout, text};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::widgets::{big_value, button, labelled};

pub fn scanning(
    view: &mut DiskView,
    window: &mut Window,
    cx: &mut Context<DiskView>,
) -> AnyElement {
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
