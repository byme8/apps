use gpui::{AnyElement, Context, IntoElement, Window, div, prelude::*, px};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{Segment, segmented};

use super::changes::LeftMode;
use super::compare::BAR_HEIGHT;
use super::keys::chord_label;
use super::layout::fade_in;
use super::shell::Shell;

fn key_of(mode: LeftMode) -> &'static str {
    match mode {
        LeftMode::Branches => "1",
        LeftMode::Changes => "2",
        LeftMode::Repos => "3",
    }
}

impl Shell {
    pub fn left_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let body = match self.changes.mode {
            LeftMode::Repos => fade_in(
                "left-repos",
                self.repos_pane(cx).inspect_as("repository tree"),
            ),
            LeftMode::Branches => fade_in(
                "left-branches",
                self.branch_pane(cx).inspect_as("branch tree"),
            ),
            LeftMode::Changes => fade_in("left-changes", self.changes_pane(window, cx)),
        };
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(palette().panel)
            .child(self.mode_switch(cx).inspect_as("mode tabs"))
            .child(div().flex_1().min_h_0().child(body))
            .inspect_as("left pane")
            .into_any_element()
    }

    fn mode_switch(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let n = self.work.total();
        let (changes, changes_hint) = if let Some(error) = &self.changes.error {
            (
                "Changes".to_string(),
                format!("Working tree changes: stage, discard and commit. {error}"),
            )
        } else if n == 0 {
            (
                "Changes".to_string(),
                "Working tree changes: stage, discard and commit. The working tree is clean."
                    .to_string(),
            )
        } else {
            (
                format!("Changes {n}"),
                format!(
                    "Working tree changes: stage, discard and commit. {}.",
                    self.changes().1
                ),
            )
        };
        let mut modes: Vec<(LeftMode, String, String)> = Vec::new();
        if let Some(ws) = &self.workspace {
            modes.push((
                LeftMode::Repos,
                format!("Repositories {}", ws.repos.len()),
                "Repositories in this folder: click one to see its current branch, double-click to open its branches".into(),
            ));
        }
        if self.repo.is_some() {
            modes.push((LeftMode::Branches, "Branches".into(), "Branch tree".into()));
            modes.push((LeftMode::Changes, changes, changes_hint));
        }
        let current = self.changes.mode;
        let active = modes.iter().position(|m| m.0 == current).unwrap_or(0);
        let order: Vec<LeftMode> = modes.iter().map(|m| m.0).collect();
        let segments = modes.into_iter().map(|(mode, label, hint)| {
            Segment::new(label).tooltip(format!("{hint} ({})", chord_label(key_of(mode))))
        });
        let this = cx.entity().downgrade();
        let tabs = segmented("mode-tabs", segments, active, move |i, window, cx| {
            if let Some(&mode) = order.get(i) {
                let _ = this.update(cx, |shell, cx| shell.set_left_mode(mode, window, cx));
            }
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(BAR_HEIGHT))
            .px(px(space::ITEM_X))
            .border_b_1()
            .border_color(palette().line)
            .child(tabs)
    }
}
