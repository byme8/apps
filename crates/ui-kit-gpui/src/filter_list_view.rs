use std::time::Instant;

use gpui::{AnyElement, ClickEvent, Context, Div, MouseButton, Role, Window, div, prelude::*, px};

use crate::columns::empty_note;
use crate::dialog::popover_panel;
use crate::filter_list::{
    DETAIL_ROW_HEIGHT, FilterList, FilterListEvent, KEY_CONTEXT, LIST_MAX_HEIGHT, PANEL_PAD,
    ROW_HEIGHT, SelectNext, SelectPrev, ToggleSelected,
};
use crate::icons;
use crate::scrollbar::scrollbar;
use crate::selection::row_fill_lit;
use crate::text_field;
use crate::theme::{self, palette, space, stroke, text};
use crate::widgets::quiet_glyph_button;

const ROW_GROUP: &str = "filter-list-row";
const GLYPH_SIZE: f32 = 16.0;

impl FilterList {
    fn row(&self, at: usize, two_line: bool, now: Instant, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let item = &self.items[self.shown[at]];
        let selected = self.cursor == Some(at);
        let name_color = if selected {
            p.text_strong
        } else {
            item.color.unwrap_or(p.text)
        };
        let label = div()
            .min_w_0()
            .truncate()
            .text_color(name_color)
            .when(two_line, |d| d.font_weight(theme::STRONG))
            .child(item.label.clone());
        let words = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(label)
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
            .px(px(space::ITEM_X));
        let highlight = self.glide.highlight(at, now);
        let inner = if item.disabled {
            base
        } else {
            row_fill_lit(base, selected, highlight, ROW_GROUP)
        }
        .children(
            item.glyph
                .map(|code| icons::glyph(code, GLYPH_SIZE, p.icon, cx)),
        )
        .child(words)
        .when(item.checked, |d| {
            d.child(div().flex_none().child(icons::check(p.accent)))
        })
        .when_some(item.trailing.clone(), |d, trailing| {
            d.child(
                div()
                    .flex_none()
                    .text_size(px(text::SMALL))
                    .text_color(if selected { p.text_strong } else { p.text_dim })
                    .child(trailing),
            )
        });
        let row = div()
            .id(("filter-row", at))
            .role(Role::ListBoxOption)
            .aria_label(item.label.clone())
            .aria_selected(selected || item.checked)
            .debug_selector(move || format!("filter-row-{at}"))
            .group(ROW_GROUP)
            .flex_none()
            .w_full()
            .h(px(if two_line {
                DETAIL_ROW_HEIGHT
            } else {
                ROW_HEIGHT
            }))
            .when(item.faded, |d| d.opacity(theme::DISABLED_ALPHA))
            .child(inner);
        if item.disabled {
            row.into_any_element()
        } else {
            row.cursor_pointer()
                .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                    this.clicked(at, event.modifiers().shift, cx);
                }))
                .into_any_element()
        }
    }

    fn footer(&self, cx: &mut Context<Self>) -> Option<Div> {
        if self.footer.is_empty() {
            return None;
        }
        let p = palette();
        let button = |i: usize, cx: &mut Context<Self>| {
            let a = &self.footer[i];
            quiet_glyph_button(("filter-action", i), a.glyph, a.label.clone(), a.enabled)
                .when(a.enabled, |b| {
                    b.on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                        cx.emit(FilterListEvent::Action(i))
                    }))
                })
                .into_any_element()
        };
        let (mut start, mut end) = (Vec::new(), Vec::new());
        for (i, action) in self.footer.iter().enumerate() {
            let b = button(i, cx);
            if action.end {
                end.push(b)
            } else {
                start.push(b)
            }
        }
        Some(
            div()
                .flex()
                .items_center()
                .gap(px(space::ITEM_X / 2.0))
                .pt(px(PANEL_PAD))
                .border_t(px(stroke::HAIRLINE))
                .border_color(p.line)
                .children(start)
                .child(div().flex_1())
                .children(end),
        )
    }
}

impl Render for FilterList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        self.glide.follow(self.cursor, now);
        if self.glide.moving(now) {
            window.request_animation_frame();
        }
        let two_line = self.items.iter().any(|i| i.detail.is_some());
        let rows: Vec<AnyElement> = (0..self.shown.len())
            .map(|at| self.row(at, two_line, now, cx))
            .collect();
        let list = div()
            .id("filter-list-rows")
            .role(Role::ListBox)
            .flex()
            .flex_col()
            .flex_auto()
            .min_h_0()
            .max_h(px(LIST_MAX_HEIGHT))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .when(rows.is_empty(), |d| d.child(empty_note(self.empty.clone())))
            .children(rows);
        let footer = self.footer(cx);
        popover_panel()
            .key_context(KEY_CONTEXT)
            .debug_selector(|| "filter-list".into())
            .w(px(self.width))
            .p(px(PANEL_PAD))
            .gap(px(PANEL_PAD))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down_out(cx.listener(|_, _, _, cx| cx.emit(FilterListEvent::Dismissed)))
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.select_next(cx)))
            .on_action(cx.listener(|this, _: &SelectPrev, _, cx| this.select_prev(cx)))
            .when(self.toggles, |panel| {
                panel.on_action(cx.listener(|this, _: &ToggleSelected, _, cx| this.toggle(cx)))
            })
            .capture_action(cx.listener(|this, _: &text_field::Home, _, cx| {
                cx.stop_propagation();
                this.select_first(cx);
            }))
            .capture_action(cx.listener(|this, _: &text_field::End, _, cx| {
                cx.stop_propagation();
                this.select_last(cx);
            }))
            .child(div().flex_none().child(self.field.clone()))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_auto()
                    .min_h_0()
                    .child(list)
                    .child(scrollbar("filter-list-bar", self.scroll.clone())),
            )
            .when_some(footer, |d, f| d.child(f.flex_none()))
    }
}
