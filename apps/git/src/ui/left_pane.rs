use gpui::{AnyElement, ClickEvent, Context, IntoElement, Window, div, prelude::*, px};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{quiet_button, tip};

use super::changes::LeftMode;
use super::compare::BAR_HEIGHT;
use super::layout::fade_in;
use super::shell::Shell;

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
        let p = palette();
        let current = self.changes.mode;
        let n = self.work.total();
        let tab = |id: &'static str, label: String, mode: LeftMode, hint: &'static str| {
            quiet_button(id, label, true)
                .when(current == mode, |b| {
                    b.bg(p.select).text_color(p.text_strong)
                })
                .tooltip(tip(hint))
                .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                    shell.set_left_mode(mode, window, cx)
                }))
        };
        let changes = if n == 0 {
            "Changes".to_string()
        } else {
            format!("Changes {n}")
        };
        let has_repo = self.repo.is_some();
        let repos = self.workspace.as_ref().map(|ws| {
            tab(
                "mode-repos",
                format!("Repositories {}", ws.repos.len()),
                LeftMode::Repos,
                "Repositories in this folder: click one to see its current branch, double-click to open its branches",
            )
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.0))
            .h(px(BAR_HEIGHT))
            .px(px(space::ITEM_X))
            .border_b_1()
            .border_color(p.line)
            .children(repos)
            .when(has_repo, |d| {
                d.child(tab(
                    "mode-branches",
                    "Branches".into(),
                    LeftMode::Branches,
                    "Branch tree",
                ))
                .child(tab(
                    "mode-changes",
                    changes,
                    LeftMode::Changes,
                    "Working tree changes: stage, discard and commit",
                ))
            })
    }
}
