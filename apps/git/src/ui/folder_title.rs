use gpui::{ClickEvent, Context, DismissEvent, Div, Window, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{palette, space, stroke, text};
use ui_kit_gpui::widgets::{quiet_button, quiet_glyph_button, tip};

use super::shell::Shell;
use crate::git::batch::BatchKind;
use crate::git::ops::PullMode;

const CARET_PAD_X: f32 = 4.0;
const SPLIT_RULE: f32 = 14.0;

impl Shell {
    fn batch_spin(&self, wanted: fn(BatchKind) -> bool, window: &mut Window) -> Option<f64> {
        let kind = self.workspace.as_ref()?.folder.batch?.0;
        if !wanted(kind) {
            return None;
        }
        window.request_animation_frame();
        Some(self.ops.started.elapsed().as_secs_f64())
    }

    fn folder_button(
        id: &'static str,
        mark: char,
        label: String,
        enabled: bool,
        spin: Option<f64>,
    ) -> gpui::Stateful<Div> {
        match spin {
            Some(now) => quiet_button(id, label, false)
                .flex_row_reverse()
                .child(spinner(now, text::BODY, palette().text_dim)),
            None => quiet_glyph_button(id, mark, label, enabled),
        }
    }

    pub fn folder_actions(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let busy = self.busy();
        let behind = self
            .workspace
            .as_ref()
            .map_or(0, |w| w.status.values().filter(|s| s.behind > 0).count());
        let pull_label = match behind {
            0 => "Pull all".to_string(),
            n => format!("Pull all ↓{n}"),
        };
        let fetch_spin = self.batch_spin(|k| k == BatchKind::Fetch, window);
        let pull_spin = self.batch_spin(|k| matches!(k, BatchKind::Pull(_)), window);
        let fetch = Self::folder_button(
            "folder-fetch",
            glyph::CLOUD_ARROW_DOWN,
            "Fetch all".into(),
            !busy,
            fetch_spin,
        )
        .occlude()
        .hoverable_tooltip(tip(
            "Fetch every repository in this folder from all its remotes and prune deleted branches",
        ))
        .on_click(
            cx.listener(|shell, _: &ClickEvent, _, cx| shell.run_batch(BatchKind::Fetch, None, cx)),
        );
        let pull = Self::folder_button("folder-pull", glyph::IMPORT, pull_label, !busy, pull_spin)
            .occlude()
            .hoverable_tooltip(tip(
                "Fast-forward every repository's current branch from its upstream",
            ))
            .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| {
                shell.run_batch(BatchKind::Pull(PullMode::FastForward), None, cx)
            }));
        let caret = quiet_glyph_button("folder-pull-menu", glyph::CARET_DOWN, "", !busy)
            .occlude()
            .gap_0()
            .px(px(CARET_PAD_X))
            .hoverable_tooltip(tip("Pull all with rebase or merge"))
            .on_click(cx.listener(|shell, _: &ClickEvent, window, cx| {
                shell.open_pull_all_menu(window, cx)
            }));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X / 2.0))
            .child(self.refresh_button(cx))
            .child(fetch)
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .child(pull)
                    .child(
                        div()
                            .flex_none()
                            .w(px(stroke::HAIRLINE))
                            .h(px(SPLIT_RULE))
                            .bg(p.line),
                    )
                    .child(caret)
                    .child(self.chrome.pull_all_anchor.probe()),
            )
    }

    fn open_pull_all_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() || self.menu.is_some() {
            return;
        }
        let this = cx.entity().downgrade();
        let items = [
            ("Pull all (fast-forward)", PullMode::FastForward),
            ("Pull all (rebase)", PullMode::Rebase),
            ("Pull all (merge)", PullMode::Merge),
        ]
        .into_iter()
        .map(|(label, mode)| {
            let this = this.clone();
            MenuItem::action(label, true, move |_, cx| {
                let _ = this.update(cx, |shell, cx| {
                    shell.run_batch(BatchKind::Pull(mode), None, cx)
                });
            })
        })
        .collect();
        let Some(anchor) = self.chrome.pull_all_anchor.get() else {
            return;
        };
        let menu = cx.new(|cx| ContextMenu::anchored_to(anchor, items, window, cx));
        let subscription = cx.subscribe(&menu, |shell, _, _: &DismissEvent, cx| {
            shell.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, subscription));
        cx.notify();
    }
}
