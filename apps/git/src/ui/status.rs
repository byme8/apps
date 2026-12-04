use std::time::Duration;

use gpui::{
    Animation, AnimationExt, ElementId, IntoElement, ParentElement, Styled, Window, div,
    prelude::*, px,
};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::ease;
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{palette, space, text};
use ui_kit_gpui::widgets::tip;

use super::format;
use super::shell::Shell;

const SPINNER_SIZE: f32 = 14.0;
const PAD_X: f32 = 14.0;
const PAD_Y: f32 = 5.0;
const GAP: f32 = 18.0;
const RESULT_FADE: Duration = Duration::from_millis(200);

impl Shell {
    pub fn status_bar(&self, window: &mut Window) -> impl IntoElement + use<> {
        let p = palette();
        let total = self.log.commits.len();
        let (left, color) = if self.repo.is_none() {
            (String::new(), p.text_dim)
        } else if let Some(e) = &self.log.error {
            (format!("The history could not be read: {e}"), p.danger_text)
        } else if self.log.filtered() {
            let more = if self.log.loading {
                ", still loading"
            } else {
                ""
            };
            (
                format!(
                    "Showing {} of {}{more}.",
                    format::count(self.log.len()),
                    format::commits(total)
                ),
                p.text,
            )
        } else if self.log.loading {
            (
                format!("Loading history... {}", format::commits(total)),
                p.text,
            )
        } else {
            (format::commits(total), p.text_dim)
        };
        let op = if let Some(label) = self.ops.running.clone() {
            window.request_animation_frame();
            let now = self.ops.started.elapsed().as_secs_f64();
            Some(
                div()
                    .id("op-status")
                    .flex()
                    .items_center()
                    .gap(px(space::ITEM_X))
                    .text_color(p.text)
                    .child(spinner(now, SPINNER_SIZE, p.text_dim))
                    .child(label)
                    .into_any_element(),
            )
        } else {
            self.ops.note.clone().map(|(note, error)| {
                div()
                    .id("op-status")
                    .min_w_0()
                    .truncate()
                    .text_color(if error { p.danger_text } else { p.text })
                    .tooltip(tip(note.clone()))
                    .child(note)
                    .with_animation(
                        ElementId::Name(format!("op-result-{}", self.ops.results).into()),
                        Animation::new(RESULT_FADE).with_easing(|t| ease(f64::from(t), 1.0)),
                        |d, t| d.opacity(t),
                    )
                    .into_any_element()
            })
        };
        let (left, right) = match op {
            Some(op) => (op, Some(div().flex_none().text_color(color).child(left))),
            None => (
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(color)
                    .child(left)
                    .into_any_element(),
                None,
            ),
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(px(GAP))
            .px(px(PAD_X))
            .py(px(PAD_Y))
            .bg(p.panel)
            .border_t_1()
            .border_color(p.line)
            .text_size(px(text::BODY))
            .text_color(p.text_dim)
            .whitespace_nowrap()
            .when(self.repo.is_none(), |d| d.hidden())
            .child(left)
            .children(right)
            .inspect_as("status bar")
    }
}
