use gpui::{AnyElement, Context, IntoElement, Window, div, prelude::*, px};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::table::CELL_PAD_X;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{Segment, segmented};

use super::changes::LeftMode;
use super::compare::BAR_HEIGHT;
use super::keys::chord_label;
use super::layout::fade_in;
use super::shell::Shell;

const TABS: [LeftMode; 3] = [LeftMode::Branches, LeftMode::Changes, LeftMode::Files];

fn key_of(mode: LeftMode) -> &'static str {
    match mode {
        LeftMode::Branches | LeftMode::Repos => "1",
        LeftMode::Changes => "2",
        LeftMode::Files => "3",
    }
}

impl Shell {
    pub fn left_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        if self.at_folder() {
            let count = self
                .workspace
                .as_ref()
                .map_or(0, |w| w.repos.iter().filter(|r| r.opens()).count());
            let header = div()
                .flex()
                .flex_none()
                .items_center()
                .h(px(BAR_HEIGHT))
                .px(px(space::ROW_INSET_X + CELL_PAD_X))
                .border_b_1()
                .border_color(p.line)
                .text_color(p.text_dim)
                .child(format!("Repositories · {count}"));
            return div()
                .flex()
                .flex_col()
                .size_full()
                .bg(p.panel)
                .child(header)
                .child(div().flex_1().min_h_0().child(fade_in(
                    "left-repos",
                    self.repos_pane(cx).inspect_as("repository tree"),
                )))
                .inspect_as("left pane")
                .into_any_element();
        }
        let body = match self.changes.mode {
            LeftMode::Repos | LeftMode::Branches => fade_in(
                "left-branches",
                self.branch_pane(cx).inspect_as("branch tree"),
            ),
            LeftMode::Changes => fade_in("left-changes", self.changes_pane(window, cx)),
            LeftMode::Files => fade_in(
                "left-files",
                self.files_pane(window, cx).inspect_as("file tree"),
            ),
        };
        let scope = self.scope_row(cx).map(|s| s.inspect_as("repository scope"));
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(p.panel)
            .children(scope)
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
        let modes: Vec<(LeftMode, String, String)> = vec![
            (LeftMode::Branches, "Branches".into(), "Branch tree".into()),
            (LeftMode::Changes, changes, changes_hint),
            (
                LeftMode::Files,
                "Files".into(),
                "Files and folders of this repository: click a file to see its contents".into(),
            ),
        ];
        let current = self.changes.mode;
        let active = TABS.iter().position(|m| *m == current).unwrap_or(0);
        let segments = modes.into_iter().map(|(mode, label, hint)| {
            Segment::new(label).tooltip(format!("{hint} ({})", chord_label(key_of(mode))))
        });
        let this = cx.entity().downgrade();
        let tabs = segmented("mode-tabs", segments, active, move |i, window, cx| {
            if let Some(&mode) = TABS.get(i) {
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
