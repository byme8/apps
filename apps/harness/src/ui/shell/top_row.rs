use gpui::{Context, Div, Stateful, Window, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{icon_button, labelled, tip};
use ui_kit_gpui::{chrome, glyph};

use super::Shell;
use crate::ui::{details, settings};

const APP_NAME: &str = "Harness";
const HEAD_PAD_RIGHT: f32 = 10.0;
const DRAG_AREA_MIN: f32 = 40.0;
const FOOT_HEIGHT: f32 = 44.0;
const FOOT_PAD: f32 = 11.0;

impl Shell {
    pub(super) fn sidebar_head(&self) -> Stateful<Div> {
        let name = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_size(px(text::READING))
            .font_weight(theme::MEDIUM)
            .text_color(palette().text_dim)
            .child(APP_NAME);
        chrome::tall_row("sidebar-head", &self.title)
            .w_full()
            .pl(px(chrome::leading_inset()))
            .pr(px(HEAD_PAD_RIGHT))
            .child(name)
    }

    pub(super) fn sidebar_foot(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex_none()
            .w_full()
            .flex()
            .items_center()
            .h(px(FOOT_HEIGHT))
            .px(px(FOOT_PAD))
            .child(settings::gear(cx.entity()))
    }

    pub(super) fn top_row(
        &self,
        is_alone: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = palette();
        let has_tabs = self.active.is_some();
        let takes_drop = has_tabs && cx.has_active_drag();
        let tabs = has_tabs.then(|| {
            div()
                .flex_initial()
                .min_w_0()
                .occlude()
                .when(takes_drop, |d| d.flex_1())
                .child(self.bar.clone())
        });
        let free = div().flex_none().min_w(px(DRAG_AREA_MIN));
        let gear = is_alone.then(|| {
            div()
                .flex_none()
                .mr(px(space::ITEM_X))
                .child(settings::gear(cx.entity()))
        });
        let toggles = self.active.map(|thread| {
            div()
                .flex()
                .flex_none()
                .gap(px(space::ITEM_X / 2.0))
                .mr(px(details::place::GAP))
                .child(self.terminal_toggle(thread, cx))
                .children(self.shown_pane().map(|_| Self::details_toggle(cx)))
        });
        chrome::tall_row("top-row", &self.title)
            .w_full()
            .bg(p.canvas)
            .when(is_alone, |d| d.pl(px(chrome::leading_inset())))
            .children(tabs)
            .child(free.when(!takes_drop, |d| d.flex_1()))
            .children(gear)
            .children(toggles)
            .child(chrome::window_controls(window, p.canvas))
    }

    fn details_toggle(cx: &mut Context<Self>) -> Stateful<Div> {
        let toggle = icon_button("details-toggle", glyph::ARTICLE, None, true);
        labelled(toggle, "Thread details")
            .flex_none()
            .occlude()
            .hoverable_tooltip(tip(details::TOGGLE_TIP))
            .on_click(cx.listener(|shell, _, window, cx| shell.toggle_details(window, cx)))
    }
}
