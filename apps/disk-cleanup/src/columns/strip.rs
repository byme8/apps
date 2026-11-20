use std::ops::Range;

use gpui::{
    AnyElement, Context, ElementId, MouseButton, MouseDownEvent, ScrollHandle, ScrollStrategy,
    UniformListScrollHandle, Window, div, point, prelude::*, px, uniform_list,
};

use super::menu::{context_menu, dismiss_menu, menu_still_valid};
use super::rows::{header, rows};
use super::{Col, ColumnView, start_autoscroll};
use crate::app::DiskView;
use crate::state::{COLUMN_TIMING, HIGHLIGHT_TIME};
use crate::theme::{self, layout};
use ui_kit_gpui::columns as kit;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::Tween;

pub fn render(view: &mut DiskView, window: &mut Window, cx: &mut Context<DiskView>) -> AnyElement {
    let scroll_to_focus = std::mem::take(&mut view.state.scroll_to_focus);
    if view
        .columns
        .menu
        .as_ref()
        .is_some_and(|m| !menu_still_valid(&view.state, m))
    {
        dismiss_menu(view);
    }
    let now = view.state.now;
    let state = &view.state;
    let ui = &mut view.columns;
    let Some(tree) = &state.tree else {
        ui.views.clear();
        return div().into_any_element();
    };
    let focus_col = state.focus_col();
    let row_h = layout::ROW_HEIGHT;
    let col_w = layout::COL_WIDTH;
    let mut animating = false;
    let mut page_rows = None;
    let mut keys = Vec::new();
    let mut spans = Vec::new();
    let mut strip = div()
        .id("columns")
        .flex()
        .flex_row()
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_x_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(&ui.strip);
    let mut focus_span: Option<(f32, f32)> = None;
    let mut left = 0.0;

    for (index, motion) in state.columns.iter().enumerate() {
        let live = motion.live();
        let shown = motion.shown(now, &COLUMN_TIMING);
        let sliding = motion.slides || !live;
        let reveal = if sliding { col_w * shown } else { col_w };
        let reserved = if live { col_w } else { reveal };
        let opacity = if sliding { shown } else { 0.4 + 0.6 * shown };
        let parent = motion.key;
        let pnode = tree.get(parent);
        let children = state.children(parent);
        let selected = state.selection.get(index).copied();
        let focused = live && index == focus_col;
        let focus_index = selected.and_then(|s| children.iter().position(|&c| c == s));

        let key = (index, parent);
        keys.push(key);
        let cv = ui.views.entry(key).or_insert_with(|| ColumnView {
            scroll: UniformListScrollHandle::new(),
            highlight: None,
        });
        let highlight = focus_index.map(|i| {
            let target = (i as f32 * row_h) as f64;
            let tween = cv
                .highlight
                .get_or_insert_with(|| Tween::new(target, HIGHLIGHT_TIME));
            tween.set(target, now);
            animating |= tween.moving(now);
            tween.value(now) as f32
        });
        if live
            && scroll_to_focus
            && let Some(i) = focus_index
        {
            cv.scroll.scroll_to_item(i, ScrollStrategy::Nearest);
        }
        if focused && let Some(size) = cv.scroll.0.borrow().last_item_size {
            page_rows = Some(((f32::from(size.item.height) / row_h) as usize).max(1));
        }
        if live && (index == focus_col || index == focus_col + 1) {
            let span = (left, left + col_w);
            focus_span = Some(focus_span.map_or(span, |(l, _)| (l, span.1)));
        }
        spans.push((left, left + reserved, key));
        left += reserved;

        let c = Col {
            index,
            parent,
            parent_size: pnode.size,
            selected,
            focused,
            live,
            grow: motion.opening(now, &COLUMN_TIMING),
            highlight,
        };
        let body = if children.is_empty() {
            kit::empty_note(if pnode.error {
                "This folder could not be read."
            } else {
                "This folder is empty."
            })
            .into_any_element()
        } else {
            let mut list = uniform_list(
                ElementId::from(("rows", parent)),
                children.len(),
                cx.processor(move |view: &mut DiskView, range: Range<usize>, _, cx| {
                    rows(&view.state, c, range, cx)
                }),
            )
            .track_scroll(&cv.scroll)
            .flex_1()
            .min_h_0();
            if focused && let Some(y) = highlight {
                list = list.with_decoration(kit::FocusOutline { y });
            }
            list.into_any_element()
        };
        let content = div()
            .absolute()
            .top_0()
            .left(px(reveal - col_w))
            .w(px(col_w))
            .h_full()
            .flex()
            .flex_col()
            .opacity(opacity)
            .child(header(state, tree, c, cx))
            .child(body);
        strip = strip.child(
            div()
                .id(("column", index))
                .flex_none()
                .h_full()
                .w(px(reserved))
                .child(
                    div()
                        .relative()
                        .h_full()
                        .w(px(reveal))
                        .overflow_hidden()
                        .child(content)
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .right_0()
                                .w(px(1.0))
                                .h_full()
                                .bg(theme::palette().line),
                        )
                        .inspect_as("column"),
                ),
        );
    }

    ui.views.retain(|k, _| keys.contains(k));
    if scroll_to_focus && let Some((l, r)) = focus_span {
        scroll_strip_to(&ui.strip, l, r, left);
    }
    ui.spans = spans;
    if let Some(auto) = &mut ui.auto {
        let list = auto
            .column
            .and_then(|k| ui.views.get(&k))
            .map(|cv| cv.scroll.0.borrow().base_handle.clone());
        auto.step(window.mouse_position(), &ui.strip, list.as_ref());
        animating = true;
    }
    if animating {
        window.request_animation_frame();
    }

    let mut root = div()
        .relative()
        .flex()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .on_mouse_down(
            MouseButton::Middle,
            cx.listener(|view, ev: &MouseDownEvent, _, cx| start_autoscroll(view, ev.position, cx)),
        )
        .child(strip);
    if let Some(auto) = &ui.auto {
        root = root.child(auto.overlay(cx.weak_entity()));
    }
    if let Some(menu) = &ui.menu
        && tree.is_alive(menu.id)
    {
        root = root.child(context_menu(state, tree, menu, cx));
    }
    if let Some(rows) = page_rows {
        view.state.page_rows = rows;
    }
    root.into_any_element()
}

fn scroll_strip_to(handle: &ScrollHandle, left: f32, right: f32, content: f32) {
    let width = f32::from(handle.bounds().size.width);
    if width <= 0.0 {
        return;
    }
    let current = -f32::from(handle.offset().x);
    let mut target = current;
    if right > target + width {
        target = right - width;
    }
    if left < target {
        target = left;
    }
    target = target.clamp(0.0, (content - width).max(0.0));
    if target != current {
        handle.set_offset(point(px(-target), handle.offset().y));
    }
}
