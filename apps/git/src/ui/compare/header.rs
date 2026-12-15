use std::rc::Rc;

use gpui::{AnyElement, Context, Window, div, prelude::*, px};
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::status_cell::conflict_color;
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{Segment, segmented, tip};

use crate::git::changes::DiffMode as ChangeMode;

use super::diff_pane::SPINNER_SIZE;
use super::diff_title::SideToggle;
use super::load::Slot;
use super::view::{CompareView, ConflictSide};

const CONFLICT_BAR_HEIGHT: f32 = 28.0;
const CONFLICT_LABEL_ALPHA: f32 = 0.8;

impl CompareView {
    pub fn fork_status(&mut self, window: &mut Window) -> Option<AnyElement> {
        let p = palette();
        self.refs.as_ref()?;
        let busy = self.busy().then(|| {
            window.request_animation_frame();
            spinner(
                self.started.elapsed().as_secs_f64(),
                SPINNER_SIZE,
                p.text_dim,
            )
        })?;
        Some(div().flex_none().child(busy).into_any_element())
    }

    fn fork_point(&self) -> String {
        match &self.comparison {
            Slot::Ready(c) => match &c.merge_base {
                Some(h) => format!(" Forked at {}.", h.chars().take(7).collect::<String>()),
                None => " No common ancestor.".into(),
            },
            _ => String::new(),
        }
    }

    pub fn mode_toggle(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (a, b) = self.short_refs()?;
        let since_hint = if self.forkless {
            format!(
                "{a} and {b} share no commit, so there is no fork point; showing {b} versus {a} now"
            )
        } else {
            format!(
                "Changes on {b} since it forked from {a} ({a}...{b}).{}",
                self.fork_point()
            )
        };
        let items = [
            Segment::new("Since fork")
                .tooltip(since_hint)
                .enabled(!self.forkless),
            Segment::new("Now").tooltip(format!(
                "{b} versus {a} now: the latest {a} against the latest {b} ({a}..{b})"
            )),
        ];
        let active = usize::from(self.mode == ChangeMode::Now);
        let this = cx.entity().downgrade();
        let toggle = segmented("compare-mode", items, active, move |i, _, cx| {
            let mode = if i == 0 {
                ChangeMode::SinceMergeBase
            } else {
                ChangeMode::Now
            };
            let _ = this.update(cx, |v, cx| v.set_mode(mode, cx));
        });
        Some(toggle.occlude().into_any_element())
    }

    pub(super) fn side_toggle(&self, cx: &mut Context<Self>) -> Option<SideToggle> {
        let (a, b) = self.short_refs()?;
        let this = cx.entity().downgrade();
        Some(SideToggle {
            labels: [format!("Base \u{2192} {a}"), format!("Base \u{2192} {b}")],
            active: usize::from(self.conflict_side == ConflictSide::Theirs),
            on_select: Rc::new(move |i, _, cx| {
                let side = if i == 0 {
                    ConflictSide::Ours
                } else {
                    ConflictSide::Theirs
                };
                let _ = this.update(cx, |v, cx| v.set_conflict_side(side, cx));
            }),
        })
    }

    pub(super) fn conflict_bar(&mut self) -> Option<AnyElement> {
        let p = palette();
        if self.inspect.is_some() {
            return None;
        }
        let (_, path) = self.selected.as_ref()?;
        let conflict = self.conflicts().iter().find(|c| c.path == *path)?.clone();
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
        Some(
            div()
                .id("conflict-bar")
                .flex()
                .flex_none()
                .items_center()
                .gap(px(space::ITEM_X))
                .h(px(CONFLICT_BAR_HEIGHT))
                .px(px(space::INSET_PAD))
                .border_b_1()
                .border_color(p.line)
                .text_size(px(text::SMALL))
                .child(
                    div()
                        .flex_none()
                        .text_color(theme::tint(conflict_color(), CONFLICT_LABEL_ALPHA))
                        .font_weight(theme::MEDIUM)
                        .child(format!("Would conflict ({kind})")),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(p.text_dim)
                        .child(message),
                )
                .hoverable_tooltip(tip(conflict.message.clone()))
                .into_any_element(),
        )
    }
}
