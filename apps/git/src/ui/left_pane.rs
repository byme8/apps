use gpui::{
    AnyElement, ClickEvent, Context, IntoElement, MouseButton, MouseUpEvent, Window, div,
    prelude::*,
};
use ui_kit_gpui::expander::{Expander, ExpanderHeading, expander_stack};
use ui_kit_gpui::glyph;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::{Segment, icon_button, labelled, segmented, tip};

use super::changes::LeftMode;
use super::keys::chord_label;
use super::layout::fade_in;
use super::shell::Shell;
use super::sidebar::{BRANCHES, REPOS, WORK};

const TABS: [LeftMode; 3] = [LeftMode::History, LeftMode::Changes, LeftMode::Files];

fn key_of(mode: LeftMode) -> &'static str {
    match mode {
        LeftMode::Branches | LeftMode::Repos => "1",
        LeftMode::Changes => "2",
        LeftMode::Files => "3",
        LeftMode::History => "4",
    }
}

impl Shell {
    pub fn left_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.changes.mode.in_work() {
            self.chrome.sidebar.tab = self.changes.mode;
        }
        self.save_sidebar(cx);
        let (first, stack) = if self.repos_shown() {
            (REPOS, self.chrome.sidebar.stack.clone())
        } else {
            (BRANCHES, self.chrome.sidebar.stack_without_repos.clone())
        };
        let mut sections = Vec::new();
        if first == REPOS {
            sections.push(self.repos_section(cx));
        }
        if self.repo.is_some() {
            sections.push(self.branches_section(cx));
            sections.push(self.work_section(window, cx));
        }
        let this = cx.entity().downgrade();
        let alone = self.repo.is_none();
        div()
            .size_full()
            .bg(palette().panel)
            .child(expander_stack(
                "left-sections",
                &stack,
                sections,
                move |i, window, cx| {
                    if !alone {
                        let _ = this
                            .update(cx, |shell, cx| shell.toggle_section(first + i, window, cx));
                    }
                },
            ))
            .inspect_as("left pane")
            .into_any_element()
    }

    fn repos_section(&mut self, cx: &mut Context<Self>) -> Expander {
        let count = self
            .workspace
            .as_ref()
            .map_or(0, |w| w.repos.iter().filter(|r| r.opens()).count());
        let overview = labelled(
            icon_button(
                "folder-overview",
                glyph::LIST,
                Some(palette().text_dim),
                true,
            ),
            "Overview",
        )
        .hoverable_tooltip(tip("Overview of every repository (Alt+Up)"))
        .on_click(cx.listener(|shell, _: &ClickEvent, window, cx| shell.back_to_folder(window, cx)))
        .into_any_element();
        let open = self.repo.is_none() || self.chrome.sidebar.open[REPOS];
        Expander {
            heading: ExpanderHeading::Title {
                name: "Repositories".into(),
                count: count.to_string().into(),
            },
            trail: Some(overview),
            body: open.then(|| {
                self.repos_pane(cx)
                    .inspect_as("repository tree")
                    .into_any_element()
            }),
        }
    }

    fn branches_section(&mut self, cx: &mut Context<Self>) -> Expander {
        let body = self.chrome.sidebar.open[BRANCHES].then(|| {
            div()
                .size_full()
                .capture_any_mouse_down(cx.listener(|shell, _, window, cx| {
                    shell.use_section(LeftMode::Branches, window, cx)
                }))
                .child(self.branch_pane(cx).inspect_as("branch tree"))
                .into_any_element()
        });
        Expander {
            heading: ExpanderHeading::Title {
                name: "Branches".into(),
                count: self.refs.locals.len().to_string().into(),
            },
            trail: None,
            body,
        }
    }

    fn work_section(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Expander {
        let tab = self.chrome.sidebar.tab;
        let body = self.chrome.sidebar.open[WORK].then(|| {
            let pane = match tab {
                LeftMode::Files => fade_in(
                    "left-files",
                    self.files_pane(window, cx).inspect_as("file tree"),
                ),
                LeftMode::History => fade_in(
                    "left-history",
                    self.history_pane(cx).inspect_as("history list"),
                ),
                LeftMode::Changes | LeftMode::Branches | LeftMode::Repos => {
                    fade_in("left-changes", self.changes_pane(window, cx))
                }
            };
            div()
                .size_full()
                .capture_any_mouse_down(
                    cx.listener(move |shell, _, window, cx| shell.use_section(tab, window, cx)),
                )
                .capture_any_mouse_up(cx.listener(|shell, e: &MouseUpEvent, _, cx| {
                    if e.button == MouseButton::Left && shell.menu.is_none() {
                        shell.open_first_change(cx)
                    }
                }))
                .child(pane)
                .into_any_element()
        });
        Expander {
            heading: ExpanderHeading::Custom {
                name: "History, changes and files".into(),
                content: self
                    .mode_switch(tab, cx)
                    .inspect_as("mode tabs")
                    .into_any_element(),
            },
            trail: None,
            body,
        }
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
            Segment::new(label).tooltip(format!("{hint} ({})", chord_label(key_of(mode))))
        });
        let this = cx.entity().downgrade();
        segmented("mode-tabs", segments, active, move |i, window, cx| {
            if let Some(&mode) = TABS.get(i) {
                let _ = this.update(cx, |shell, cx| {
                    shell.open_section(mode);
                    shell.set_left_mode(mode, window, cx)
                });
            }
        })
    }
}
