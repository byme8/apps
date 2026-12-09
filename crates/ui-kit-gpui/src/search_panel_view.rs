use std::time::Instant;

use gpui::{
    AnyElement, ClickEvent, Context, Div, Entity, MouseButton, Role, SharedString, Window, div,
    prelude::*, px,
};

use crate::columns::empty_note;
use crate::dialog::panel;
use crate::filter_list::{DETAIL_ROW_HEIGHT, PANEL_PAD};
use crate::scrollbar::scrollbar;
use crate::search_panel::{
    HEIGHT, KEY_CONTEXT, LIST_WIDTH, NextScope, PREVIEW_WIDTH, PrevScope, SearchPanel, SelectNext,
    SelectPrev, TOP,
};
use crate::segmented::{Segment, segmented};
use crate::selection::row_fill;
use crate::theme::{self, palette, radius, space, stroke, text};

const ROW_GROUP: &str = "search-panel-row";

impl SearchPanel {
    fn row(&self, at: usize, now: Instant, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let item = &self.rows[at];
        let selected = self.cursor == Some(at);
        let words = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(theme::STRONG)
                    .text_color(if selected { p.text_strong } else { p.text })
                    .child(item.label.clone()),
            )
            .when_some(item.detail.clone(), |d, detail| {
                d.child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(px(text::SMALL))
                        .text_color(p.text_dim)
                        .child(detail),
                )
            });
        let base = div()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X))
            .size_full()
            .px(px(space::ITEM_X))
            .rounded(px(radius::ROW));
        let inner = row_fill(base, selected, self.glide.highlight(at, now), ROW_GROUP)
            .child(words)
            .when_some(item.trailing.clone(), |d, trailing| {
                d.child(
                    div()
                        .flex_none()
                        .text_size(px(text::SMALL))
                        .text_color(p.text_dim)
                        .child(trailing),
                )
            });
        div()
            .id(("search-row", at))
            .role(Role::ListBoxOption)
            .aria_label(item.label.clone())
            .aria_selected(selected)
            .debug_selector(move || format!("search-row-{at}"))
            .group(ROW_GROUP)
            .flex_none()
            .w_full()
            .h(px(DETAIL_ROW_HEIGHT))
            .cursor_pointer()
            .child(inner)
            .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                this.select(at, cx);
                if e.click_count() > 1 {
                    this.choose(cx);
                }
            }))
            .into_any_element()
    }
}

impl Render for SearchPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        self.glide.follow(self.cursor, now);
        if self.glide.moving(now) {
            window.request_animation_frame();
        }
        let rows: Vec<AnyElement> = (0..self.rows.len())
            .map(|at| self.row(at, now, cx))
            .collect();
        let empty = self
            .note
            .clone()
            .unwrap_or_else(|| SharedString::from("No matches."));
        let list = div()
            .id("search-panel-rows")
            .role(Role::ListBox)
            .flex()
            .flex_col()
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .when(rows.is_empty(), |d| d.child(empty_note(empty)))
            .children(rows);
        let this = cx.entity().downgrade();
        let scopes = self.scopes.iter().map(|s| Segment::new(s.clone()));
        let scope = segmented("search-scope", scopes, self.scope, move |i, window, cx| {
            let _ = this.update(cx, |p, cx| {
                p.set_scope(i, cx);
                p.focus(window, cx);
            });
        });
        div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .gap(px(PANEL_PAD))
            .child(div().flex_none().child(self.field.clone()))
            .child(div().flex_none().child(scope))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(list)
                    .child(scrollbar("search-panel-bar", self.scroll.clone())),
            )
    }
}

pub fn search_modal(search: &Entity<SearchPanel>, preview: impl IntoElement) -> Div {
    let p = palette();
    let (out, next, prev, down, up) = (
        search.clone(),
        search.clone(),
        search.clone(),
        search.clone(),
        search.clone(),
    );
    let frame = panel()
        .key_context(KEY_CONTEXT)
        .debug_selector(|| "search-modal".into())
        .flex_row()
        .w(px(LIST_WIDTH + PREVIEW_WIDTH))
        .h(px(HEIGHT))
        .p(px(PANEL_PAD))
        .gap(px(PANEL_PAD))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_down_out(move |_, _, cx| out.update(cx, |s, cx| s.dismiss(cx)))
        .on_action(move |_: &NextScope, _, cx| next.update(cx, |s, cx| s.cycle_scope(true, cx)))
        .on_action(move |_: &PrevScope, _, cx| prev.update(cx, |s, cx| s.cycle_scope(false, cx)))
        .on_action(move |_: &SelectNext, _, cx| down.update(cx, |s, cx| s.select_next(cx)))
        .on_action(move |_: &SelectPrev, _, cx| up.update(cx, |s, cx| s.select_prev(cx)))
        .child(
            div()
                .flex_none()
                .w(px(LIST_WIDTH))
                .h_full()
                .min_h_0()
                .child(search.clone()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .pl(px(PANEL_PAD))
                .border_l(px(stroke::HAIRLINE))
                .border_color(p.line)
                .overflow_hidden()
                .child(preview),
        );
    div()
        .absolute()
        .inset_0()
        .flex()
        .justify_center()
        .items_start()
        .pt(px(TOP))
        .child(frame)
}
