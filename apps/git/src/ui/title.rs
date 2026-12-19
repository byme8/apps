use gpui::{AnyElement, ClickEvent, Context, Div, Stateful, Window, div, point, prelude::*, px};
use ui_kit_gpui::chrome::{
    TITLE_HEIGHT, app_mark, leading_inset, title_slots, top_row, window_controls,
};
use ui_kit_gpui::glyph;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{palette, space, stroke, text};
use ui_kit_gpui::widgets::{icon_button, labelled, quiet_button, quiet_glyph_button, tip};

use super::key_label::with_key;
use super::keys::OpenSettings;
use super::ops_ui::OpAction;
use super::shell::Shell;
use crate::git::ops::PullMode;

pub(crate) const APP_GLYPH: char = glyph::SPLIT_HORIZONTAL;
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

    pub fn title_row(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let row = top_row("title-bar", &self.title)
            .pl(px(leading_inset()))
            .child(app_mark(APP_GLYPH, "Git", cx));
        let content = if self.at_folder() || self.repo.is_some() {
            let actions = if self.at_folder() {
                self.folder_actions(window, cx)
            } else if self.plain_folder() {
                self.plain_actions(cx)
            } else {
                self.actions(window, cx)
            };
            title_slots(leading_inset(), self.breadcrumbs(cx), actions)
        } else {
            div().flex_1()
        };
        let gear = icon_button("title-settings", glyph::GEAR, None, true)
            .occlude()
            .hoverable_tooltip(tip(with_key("Settings", &OpenSettings, cx)))
            .on_click(|_, _, cx| super::settings::open(cx));
        row.child(content.inspect_as("title content"))
            .child(gear.flex_none())
            .child(window_controls(window, palette().canvas))
            .into_any_element()
    }
}
