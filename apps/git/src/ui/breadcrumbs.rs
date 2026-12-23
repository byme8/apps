use gpui::{ClickEvent, Context, Div, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{quiet_button, tip};

use super::changes::LeftMode;
use super::key_label::{any_label, with_key};
use super::keys::{OpenBranchPicker, OpenRepoSwitcher, ShowBranches, ShowRepos};
use super::shell::Shell;

impl Shell {
    pub fn breadcrumbs(&self, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let sidebar = &self.chrome.sidebar;
        let current = sidebar.level(self.changes.mode);
        let mut row = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .text_color(p.text_dim);
        for (forward, id, mark, hint) in [
            (false, "nav-back", "←", "Back"),
            (true, "nav-forward", "→", "Forward"),
        ] {
            let enabled = sidebar.can_go(forward);
            row = row.child(
                quiet_button(id, mark, enabled)
                    .occlude()
                    .debug_selector(move || id.into())
                    .hoverable_tooltip(tip(hint))
                    .when(enabled, |b| {
                        b.on_click(
                            cx.listener(move |s, _: &ClickEvent, w, cx| s.travel(forward, w, cx)),
                        )
                    }),
            );
        }
        let folder = self.workspace_name().unwrap_or_else(|| "Folders".into());
        let mut levels = vec![(
            None,
            "crumb-folder",
            folder,
            with_key("Open a folder or switch workspace", &OpenRepoSwitcher, cx),
        )];
        if self.repos_shown() {
            let repo = self.repo.as_ref().and_then(|r| r.file_name()).map_or_else(
                || "Repositories".into(),
                |n| n.to_string_lossy().into_owned(),
            );
            levels.push((
                Some(LeftMode::Repos),
                "crumb-repo",
                repo,
                with_key("Repositories and overview", &ShowRepos, cx),
            ));
        } else if let Some(name) = self.repo_name() {
            levels[0].2 = name;
        }
        if self.repo.is_some() {
            let tab = if self.changes.mode.in_work() {
                self.changes.mode
            } else {
                sidebar.tab
            };
            let label = match tab {
                LeftMode::Files => "Files",
                LeftMode::History => "History",
                _ => "Changes",
            };
            if !self.plain_folder() {
                levels.push((
                    Some(LeftMode::Branches),
                    "crumb-branch",
                    self.head_label(),
                    format!(
                        "{}. Check out a branch with {}",
                        with_key("Browse branches", &ShowBranches, cx),
                        any_label(&OpenBranchPicker, cx)
                    ),
                ));
            }
            levels.push((
                Some(tab),
                "crumb-work",
                label.into(),
                format!("Open {label} for the current working tree"),
            ));
        }
        for (level, id, label, hint) in levels {
            if level.is_some() {
                row = row.child(div().flex_none().px(px(space::ITEM_X / 2.0)).child("/"));
            }
            let button = quiet_button(id, label.clone(), true)
                .occlude()
                .debug_selector(move || id.into())
                .min_w(px(space::CONTROL_HEIGHT))
                .flex_shrink(1.0)
                .when(level == current, |b| b.text_color(p.text_strong))
                .hoverable_tooltip(tip(format!("{label} · {hint}")))
                .on_click(
                    cx.listener(move |s, _: &ClickEvent, w, cx| s.navigate_level(level, w, cx)),
                );
            let button = match level {
                None => button.child(self.chrome.switch_anchor.probe()),
                Some(LeftMode::Branches) => button.child(self.chrome.picker_anchor.probe()),
                _ => button,
            };
            row = row.child(button);
        }
        row
    }
}
