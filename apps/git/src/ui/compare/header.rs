use gpui::{AnyElement, Context, Window, div, prelude::*, px};
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{button, quiet_button, tip};

use crate::git::changes::DiffMode as ChangeMode;

use super::diff_pane::SPINNER_SIZE;
use super::load::Slot;
use super::view::{CompareView, ConflictSide};

impl CompareView {
    fn mode_button(
        &self,
        mode: ChangeMode,
        label: String,
        hint: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = match mode {
            ChangeMode::SinceMergeBase => "mode-forked",
            ChangeMode::Now => "mode-now",
        };
        let enabled = !(self.forkless && mode == ChangeMode::SinceMergeBase);
        let b = if self.mode == mode {
            button(id, label, enabled)
        } else {
            quiet_button(id, label, enabled)
        };
        b.tooltip(tip(hint))
            .on_click(cx.listener(move |this, _, _, cx| this.set_mode(mode, cx)))
            .into_any_element()
    }

    pub(super) fn header(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let Some((a, b)) = self.short_refs() else {
            return div().into_any_element();
        };
        let base = match &self.comparison {
            Slot::Ready(c) => match &c.merge_base {
                Some(h) => format!("forked at {}", h.chars().take(7).collect::<String>()),
                None => "no common ancestor".into(),
            },
            _ => String::new(),
        };
        let since_hint = if self.forkless {
            format!(
                "{a} and {b} share no commit, so there is no fork point; showing {b} versus {a} now"
            )
        } else {
            format!("Compare {b} with the commit where it forked from {a} ({a}...{b})")
        };
        let since = self.mode_button(
            ChangeMode::SinceMergeBase,
            format!("Changes on {b} since it forked"),
            since_hint,
            cx,
        );
        let now = self.mode_button(
            ChangeMode::Now,
            format!("{b} versus {a} now"),
            format!("Compare the latest {a} with the latest {b} ({a}..{b})"),
            cx,
        );
        let busy = self.busy().then(|| {
            window.request_animation_frame();
            spinner(
                self.started.elapsed().as_secs_f64(),
                SPINNER_SIZE,
                p.text_dim,
            )
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X))
            .px(px(space::INSET_PAD))
            .py(px(space::ITEM_Y))
            .border_b_1()
            .border_color(p.line)
            .bg(p.panel)
            .child(
                div()
                    .flex_none()
                    .text_size(px(text::SECTION))
                    .font_weight(theme::STRONG)
                    .text_color(p.text_strong)
                    .child(format!("{a} \u{2194} {b}")),
            )
            .child(div().flex_none().text_color(p.text_dim).child(base))
            .children(busy)
            .child(div().flex_1())
            .child(since)
            .child(now)
            .into_any_element()
    }

    pub(super) fn conflict_bar(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = palette();
        if self.inspect.is_some() {
            return None;
        }
        let (_, path) = self.selected.as_ref()?;
        let conflict = self.conflicts().iter().find(|c| c.path == *path)?.clone();
        let (a, b) = self.short_refs()?;
        let has_stages = conflict.ours.is_some() || conflict.theirs.is_some();
        let side = |this: &Self, id: &'static str, s: ConflictSide, label: String| {
            let b = if this.conflict_side == s {
                button(id, label, true)
            } else {
                quiet_button(id, label, true)
            };
            b.on_click(cx.listener(move |v, _, _, cx| v.set_conflict_side(s, cx)))
        };
        let kind = if conflict.kind.is_empty() {
            "conflict".to_string()
        } else {
            conflict.kind.clone()
        };
        let message = conflict
            .message
            .lines()
            .find_map(|l| l.split_once("): ").map(|(_, rest)| rest.to_string()))
            .unwrap_or_default();
        let ours = has_stages.then(|| {
            side(
                self,
                "conflict-ours",
                ConflictSide::Ours,
                format!("Base \u{2192} {a}"),
            )
        });
        let theirs = has_stages.then(|| {
            side(
                self,
                "conflict-theirs",
                ConflictSide::Theirs,
                format!("Base \u{2192} {b}"),
            )
        });
        Some(
            div()
                .id("conflict-bar")
                .flex()
                .flex_none()
                .items_center()
                .gap(px(space::ITEM_X))
                .px(px(space::INSET_PAD))
                .py(px(space::ITEM_Y))
                .border_b_1()
                .border_color(p.line)
                .bg(theme::tint(p.danger, 0.12))
                .child(
                    div()
                        .flex_none()
                        .text_color(p.danger_text)
                        .font_weight(theme::STRONG)
                        .child(format!("Would conflict ({kind})")),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(p.text)
                        .child(message),
                )
                .tooltip(tip(conflict.message.clone()))
                .children(ours)
                .children(theirs)
                .into_any_element(),
        )
    }
}
