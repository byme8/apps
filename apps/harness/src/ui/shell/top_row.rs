use gpui::{Context, Div, Stateful, Window, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::tip;
use ui_kit_gpui::{chrome, glyph, icons};

use super::Shell;
use crate::ui::settings;
use crate::ui::sidebar::model::title_of;

const APP_NAME: &str = "Harness";
const HEAD_PAD_RIGHT: f32 = 10.0;
const DRAG_AREA_MIN: f32 = 40.0;
const FOOT_HEIGHT: f32 = 44.0;
const FOOT_PAD: f32 = 11.0;
const FOLDER_GLYPH: f32 = 14.0;
const HEADER_GAP: f32 = 12.0;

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
        chrome::tall_row("top-row", &self.title)
            .w_full()
            .bg(p.canvas)
            .border_b_1()
            .border_color(p.line)
            .when(is_alone, |d| d.pl(px(chrome::leading_inset())))
            .children(tabs)
            .child(free.when(!takes_drop, |d| d.flex_1()))
            .children(gear)
            .child(chrome::window_controls(window, p.canvas))
    }

    pub(super) fn thread_header(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let p = palette();
        let record = self.store.thread(self.active?)?;
        let path = record.folder.display().to_string();
        let folder = div()
            .id("thread-folder")
            .min_w_0()
            .truncate()
            .flex_shrink(chrome::BREADCRUMB_GIVE_WAY)
            .text_color(p.text_dim)
            .tooltip(tip(path.clone()))
            .child(path);
        let title = div()
            .min_w_0()
            .truncate()
            .font_weight(theme::MEDIUM)
            .text_color(p.text_strong)
            .child(title_of(record));
        let separator = div()
            .flex_none()
            .text_color(p.line_strong)
            .child(chrome::BREADCRUMB_SEPARATOR);
        Some(
            chrome::top_row("thread-header", &self.title)
                .w_full()
                .px(px(space::GUTTER))
                .gap(px(HEADER_GAP))
                .bg(p.canvas)
                .text_size(px(text::READING))
                .font_weight(theme::MEDIUM)
                .child(icons::glyph(glyph::FOLDER, FOLDER_GLYPH, p.icon, cx))
                .child(folder)
                .child(separator)
                .child(title),
        )
    }
}
