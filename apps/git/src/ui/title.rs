use gpui::{AnyElement, ClickEvent, Context, Div, Stateful, Window, div, point, prelude::*, px};
use ui_kit_gpui::chrome::{
    TITLE_HEIGHT, app_mark, leading_inset, sidebar_cell, title_slots, top_row, window_controls,
};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{palette, space, stroke, text};
use ui_kit_gpui::widgets::{icon_button, labelled, quiet_button, quiet_glyph_button, tip};
use ui_kit_gpui::{glyph, icons};

use super::keys::chord_label;
use super::layout::sidebar_width;
use super::ops_ui::OpAction;
use super::shell::Shell;
use crate::git::ops::PullMode;

const APP_GLYPH: char = glyph::SPLIT_HORIZONTAL;
const CARET_PAD_X: f32 = 4.0;
const SPLIT_RULE: f32 = 14.0;

fn action(
    id: &'static str,
    mark: char,
    label: String,
    enabled: bool,
    spin: Option<f64>,
) -> Stateful<Div> {
    match spin {
        Some(now) => quiet_button(id, label, false)
            .flex_row_reverse()
            .child(spinner(now, text::BODY, palette().text_dim)),
        None => quiet_glyph_button(id, mark, label, enabled),
    }
}

fn fetch_action(enabled: bool, spin: Option<f64>) -> Stateful<Div> {
    let button = match spin {
        Some(now) => quiet_button("title-fetch", "", false).child(spinner(
            now,
            text::BODY,
            palette().text_dim,
        )),
        None => icon_button("title-fetch", glyph::CLOUD_ARROW_DOWN, None, enabled),
    };
    labelled(button, "Fetch").flex_none()
}

impl Shell {
    fn spin_for(&self, running: fn(&OpAction) -> bool, window: &mut Window) -> Option<f64> {
        let shows = self.ops.current.as_ref().is_some_and(running);
        if shows {
            window.request_animation_frame();
        }
        shows.then(|| self.ops.started.elapsed().as_secs_f64())
    }

    fn sidebar_cell(&mut self, window: &Window, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let busy = self.busy();
        let repo_button = self.repo_name().map(|n| {
            quiet_button("repo-switch", n, !busy)
                .occlude()
                .min_w_0()
                .flex_shrink(1.0)
                .child(icons::glyph(glyph::CARET_DOWN, text::BODY, p.text_dim, cx))
                .child(self.chrome.switch_anchor.probe())
                .hoverable_tooltip(tip(if busy {
                    "Wait for the running operation to finish".to_string()
                } else {
                    format!("Switch to another repository ({})", chord_label("o"))
                }))
                .on_click(cx.listener(|shell, _: &ClickEvent, window, cx| {
                    shell.open_repo_switch(window, cx)
                }))
        });
        sidebar_cell(self.sidebar_x(window))
            .border_r_1()
            .border_color(p.line)
            .pl(px(leading_inset()))
            .pr(px(space::ITEM_X))
            .child(app_mark(APP_GLYPH, "NoBS Git", cx))
            .children(repo_button)
    }

    fn sidebar_x(&self, window: &Window) -> f32 {
        let total = f32::from(window.viewport_size().width);
        sidebar_width(&self.splits.outer, total) + stroke::HAIRLINE
    }

    fn pull_control(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let enabled = self.pull_enabled();
        let sync = self.sync();
        let spin = self.spin_for(|a| matches!(a, OpAction::Pull(_)), window);
        let probe = self.chrome.pull_anchor.probe();
        let focus = self
            .chrome
            .pull_caret
            .get_or_insert_with(|| cx.focus_handle());
        let focus = focus.clone().tab_index(0).tab_stop(enabled);
        let caret = quiet_glyph_button("title-pull-menu", glyph::CARET_DOWN, "", enabled)
            .track_focus(&focus)
            .occlude()
            .debug_selector(|| "title-pull-menu".into())
            .gap_0()
            .px(px(CARET_PAD_X))
            .hoverable_tooltip(tip("Pull with rebase or merge"))
            .when(enabled, |caret| {
                caret.on_click(cx.listener(|shell, e: &ClickEvent, window, cx| {
                    if shell.busy() || shell.menu.is_some() {
                        return;
                    }
                    let at = point(e.position().x, px(TITLE_HEIGHT));
                    shell.open_pull_menu(at, window, cx);
                }))
            });
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .child(
                action("title-pull", glyph::IMPORT, sync.pull, enabled, spin)
                    .occlude()
                    .hoverable_tooltip(tip(sync.pull_tip))
                    .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| {
                        shell.run_op(OpAction::Pull(PullMode::FastForward), cx)
                    })),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(stroke::HAIRLINE))
                    .h(px(SPLIT_RULE))
                    .bg(p.line),
            )
            .child(caret)
            .child(probe)
    }

    fn actions(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let busy = self.busy();
        let on_branch = self.head.branch.is_some() && self.head.hash.is_some();
        let has_upstream = self.head_ref().is_some_and(|r| r.upstream.is_some());
        let sync = self.sync();
        let push_branch = self.head.branch.clone().unwrap_or_default();
        let fetch_spin = self.spin_for(|a| matches!(a, OpAction::Fetch), window);
        let push_spin = self.spin_for(|a| matches!(a, OpAction::Push { .. }), window);
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X / 2.0))
            .child(self.lsp_control(cx))
            .child(self.refresh_button(cx))
            .child(
                fetch_action(!busy, fetch_spin)
                    .occlude()
                    .hoverable_tooltip(tip(
                        "Fetch: download from every remote and prune deleted branches",
                    ))
                    .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| {
                        shell.run_op(OpAction::Fetch, cx)
                    })),
            )
            .child(self.pull_control(window, cx))
            .child(
                action(
                    "title-push",
                    glyph::EXPORT,
                    sync.push,
                    !busy && on_branch,
                    push_spin,
                )
                .occlude()
                .hoverable_tooltip(tip(sync.push_tip))
                .on_click(cx.listener(move |shell, _: &ClickEvent, _, cx| {
                    shell.run_op(
                        OpAction::Push {
                            branch: push_branch.clone(),
                            has_upstream,
                        },
                        cx,
                    )
                })),
            )
    }

    fn status_buttons(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let busy = self.busy();
        let branch = quiet_button("branch-picker", self.head_label(), !busy)
            .occlude()
            .min_w_0()
            .flex_shrink(1.0)
            .text_color(p.text_strong)
            .child(icons::glyph(glyph::CARET_DOWN, text::BODY, p.text_dim, cx))
            .child(self.chrome.picker_anchor.probe())
            .hoverable_tooltip(tip(format!(
                "Check out another branch ({})",
                chord_label("b")
            )))
            .on_click(
                cx.listener(|shell, _: &ClickEvent, window, cx| shell.open_picker(window, cx)),
            );
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(px(space::ITEM_X))
            .child(branch)
            .children(self.view_controls(window, cx))
    }

    pub fn title_row(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let canvas_fill = palette().canvas;
        let row = top_row("title-bar", &self.title);
        if self.at_folder() {
            let leading_x = self.sidebar_x(window);
            let actions = self.folder_actions(window, cx);
            let content =
                title_slots(leading_x, div().flex_1(), actions).inspect_as("title content");
            return row
                .child(self.sidebar_cell(window, cx).inspect_as("title sidebar"))
                .child(content)
                .child(window_controls(window, canvas_fill))
                .into_any_element();
        }
        if self.repo.is_none() {
            return row
                .pl(px(leading_inset()))
                .child(app_mark(APP_GLYPH, "NoBS Git", cx))
                .child(div().flex_1())
                .child(window_controls(window, canvas_fill))
                .into_any_element();
        }
        let leading_x = self.sidebar_x(window);
        let sidebar = self.sidebar_cell(window, cx).inspect_as("title sidebar");
        let lead = self.status_buttons(window, cx);
        let content =
            title_slots(leading_x, lead, self.actions(window, cx)).inspect_as("title content");
        row.child(sidebar)
            .child(content)
            .child(window_controls(window, canvas_fill))
            .into_any_element()
    }
}
