use gpui::{Context, MouseMoveEvent, div, prelude::*, px, relative};

use super::hover_focus;
use crate::app::DiskView;
use crate::ops::{DriveInfo, format_size};
use crate::theme::{self, layout, radius};
use ui_kit_gpui::icons;
use ui_kit_gpui::widgets::labelled;

pub(super) fn drive_letter(drive: &DriveInfo) -> String {
    drive
        .mount
        .display()
        .to_string()
        .trim_end_matches('\\')
        .to_owned()
}

pub(super) fn drive_card(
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
    let p = theme::palette();
    let fills = theme::fills();
    let strength = if focused {
        fills.column_bar_focused
    } else {
        theme::drive_rest()
    };
    let edge = if focused { p.line_strong } else { p.line };
    let mount = drive.mount.clone();

    let mut fill = div()
        .absolute()
        .left_0()
        .top_0()
        .h_full()
        .w(relative(frac))
        .rounded_l(px(radius::CARD))
        .bg(theme::lerp(p.canvas, p.line_strong, strength))
        .border_b(px(layout::DRIVE_MARK))
        .border_color(p.accent);
    if frac >= 0.99 {
        fill = fill.rounded_r(px(radius::CARD));
    }

    let mut rule = div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(layout::DRIVE_MARK))
        .h(px(layout::DRIVE_RULE));
    for tenth in 1..10u8 {
        rule = rule.child(
            div()
                .absolute()
                .left(relative(f32::from(tenth) / 10.0))
                .top_0()
                .h_full()
                .w(px(1.0))
                .bg(p.icon_dim),
        );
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
        .child(
            div()
                .text_color(theme::palette().text_dim)
                .child(drive.label.clone()),
        );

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
        .child(rule)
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
        .on_mouse_move(
            cx.listener(move |this, _: &MouseMoveEvent, _, cx| hover_focus(this, index, cx)),
        )
        .on_click(cx.listener(move |this, _, _, cx| this.scan(mount.clone(), cx)));
    if arrow > 0.0 {
        let half = icons::ICON_BOX / 2.0;
        card = card.child(
            div()
                .absolute()
                .right(px(22.0 - half + 4.0 * (1.0 - arrow)))
                .top(px(layout::DRIVE_CARD_HEIGHT / 2.0 - half))
                .child(icons::enter_arrow(theme::tint(
                    theme::palette().text_strong,
                    arrow,
                ))),
        );
    }
    card
}
