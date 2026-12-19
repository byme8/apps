use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Context, ElementId, IntoElement, ParentElement, Styled, Window, div,
    prelude::*, px,
};
use ui_kit_gpui::chrome::{STATUS_GAP, status_bar};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::ease;
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::tip;

use super::changes::LeftMode;
use super::format;
use super::shell::Shell;

const SPINNER_SIZE: f32 = 14.0;
const RESULT_FADE: Duration = Duration::from_millis(200);

impl Shell {
    pub fn status_bar(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let p = palette();
        let total = self.log.commits.len();
        let (left, color) = if self.at_folder() {
            let ws = self.workspace.as_ref();
            let total = ws.map_or(0, |w| w.repos.iter().filter(|r| r.opens()).count());
            let changed = ws.map_or(0, |w| w.status.values().filter(|s| s.changes > 0).count());
            (
                format!("{total} repositories · {changed} with changes"),
                p.text_dim,
            )
        } else if self.repo.is_none() || self.plain_folder() {
            (String::new(), p.text_dim)
        } else if self.changes.mode == LeftMode::Changes {
            match &self.changes.error {
                Some(e) => (e.clone(), p.danger_text),
                None if !self.changes.loaded => (String::new(), p.text_dim),
                None => {
                    let w = self.work;
                    let n = |c: u32| format::count(c as usize);
                    let conflicted = match w.conflicted {
                        0 => String::new(),
                        c => format!("{} conflicted · ", n(c)),
                    };
                    (
                        format!(
                            "{conflicted}{} staged · {} changed · {} untracked",
                            n(w.staged),
                            n(w.unstaged),
                            n(w.untracked)
                        ),
                        p.text_dim,
                    )
                }
            }
        } else if self.changes.mode == LeftMode::History {
            match (self.recording_error(), self.open_history()) {
                (Some(e), _) => (
                    format!("Changes are not being recorded: {e}"),
                    p.danger_text,
                ),
                (None, None) => (String::new(), p.text_dim),
                (None, Some(h)) => (
                    format!(
                        "{} since {}",
                        format::steps(h.steps.len()),
                        &format::time_of_day(h.start)[..5]
                    ),
                    p.text_dim,
                ),
            }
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
                    .hoverable_tooltip(tip(note.clone()))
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
        let lsp = self.repo.is_some().then(|| self.lsp_control(cx));
        let trailing = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(STATUS_GAP))
            .children(right)
            .children(lsp);
        status_bar()
            .when(self.repo.is_none() && self.workspace.is_none(), |d| {
                d.hidden()
            })
            .child(left)
            .child(trailing)
            .inspect_as("status bar")
    }
}
