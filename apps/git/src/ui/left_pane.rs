use super::changes::LeftMode;
use super::key_label::with_key;
use super::keys::{ShowBranches, ShowChanges, ShowFiles, ShowHistory};
use super::layout::fade_in;
use super::shell::Shell;
use super::start_screen::repo_row;
use gpui::{Action, AnyElement, ClickEvent, Context, IntoElement, Window, div, prelude::*, px};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{Segment, quiet_button, segmented};

const TABS: [LeftMode; 3] = [LeftMode::History, LeftMode::Changes, LeftMode::Files];

fn action_of(mode: LeftMode) -> &'static dyn Action {
    match mode {
        LeftMode::Branches | LeftMode::Repos => &ShowBranches,
        LeftMode::Changes => &ShowChanges,
        LeftMode::Files => &ShowFiles,
        LeftMode::History => &ShowHistory,
    }
}

impl Shell {
    pub fn left_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let mode = self.changes.mode;
        if mode.in_work() {
            self.chrome.sidebar.tab = mode;
        }
        let (key, pane) = match self.chrome.sidebar.level(mode) {
            None => ("folders", self.folder_list(cx)),
            Some(LeftMode::Repos) => (
                "repositories",
                self.repos_pane(cx)
                    .inspect_as("repository tree")
                    .into_any_element(),
            ),
            Some(LeftMode::Branches) => (
                "branches",
                self.branch_pane(cx)
                    .inspect_as("branch tree")
                    .into_any_element(),
            ),
            Some(tab) => {
                let (key, list) = match tab {
                    LeftMode::Files => (
                        "left-files",
                        self.files_pane(window, cx)
                            .inspect_as("file tree")
                            .into_any_element(),
                    ),
                    LeftMode::History => (
                        "left-history",
                        self.history_pane(cx)
                            .inspect_as("history list")
                            .into_any_element(),
                    ),
                    _ => (
                        "left-changes",
                        self.changes_pane(window, cx).into_any_element(),
                    ),
                };
                let tabs = div()
                    .flex()
                    .flex_none()
                    .justify_center()
                    .p(px(space::ITEM_X))
                    .child(self.mode_switch(tab, cx))
                    .inspect_as("mode tabs");
                let tabs = (!self.plain_folder()).then_some(tabs);
                (
                    key,
                    div()
                        .size_full()
                        .flex()
                        .flex_col()
                        .children(tabs)
                        .child(div().flex_1().min_h_0().child(list))
                        .into_any_element(),
                )
            }
        };
        div()
            .size_full()
            .bg(palette().sidebar)
            .child(fade_in(key, pane))
            .inspect_as("left pane")
            .into_any_element()
    }

    fn folder_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut list = div()
            .id("folder-list")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        for (i, r) in self.recent.iter().enumerate() {
            list =
                list.child(repo_row(("folder", i), r, i == self.start_sel).on_click(
                    cx.listener(move |s, _: &ClickEvent, w, cx| s.choose_recent(i, w, cx)),
                ));
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .p(px(space::ITEM_X))
            .gap(px(space::ITEM_X))
            .child(
                quiet_button("browse-folder", "Open folder…", !self.busy())
                    .on_click(cx.listener(|s, _: &ClickEvent, _, cx| s.choose_folder(cx))),
            )
            .children(
                self.repo_error
                    .clone()
                    .map(|msg| div().text_color(palette().danger_text).child(msg)),
            )
            .child(list)
            .child(
                quiet_button("switch-repo", "More repositories…", !self.busy())
                    .on_click(cx.listener(|s, _: &ClickEvent, w, cx| s.open_repo_switch(w, cx))),
            )
            .into_any_element()
    }

    fn mode_switch(
        &mut self,
        current: LeftMode,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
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
            (
                LeftMode::History,
                "History".into(),
                "Every change made while this repository is open, newest first".into(),
            ),
            (LeftMode::Changes, changes, changes_hint),
            (
                LeftMode::Files,
                "Files".into(),
                "Files and folders of this repository: click a file to see its contents".into(),
            ),
        ];
        let active = TABS.iter().position(|m| *m == current).unwrap_or(1);
        let segments = modes.into_iter().map(|(mode, label, hint)| {
            Segment::new(label).tooltip(with_key(&hint, action_of(mode), cx))
        });
        let this = cx.entity().downgrade();
        segmented("mode-tabs", segments, active, move |i, window, cx| {
            if let Some(&mode) = TABS.get(i) {
                let _ = this.update(cx, |shell, cx| shell.set_left_mode(mode, window, cx));
            }
        })
    }
}
