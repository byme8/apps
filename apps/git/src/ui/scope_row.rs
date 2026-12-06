use gpui::{ClickEvent, Context, DismissEvent, Div, Window, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{quiet_button, quiet_glyph_button, tip};

use super::compare::BAR_HEIGHT;
use super::shell::Shell;
use super::workspace_status::status_stats;
use crate::git::workspace_status::RepoStatus;
use crate::recent;

fn compact(s: &RepoStatus) -> String {
    let mut parts = Vec::new();
    if s.changes > 0 {
        parts.push(format!("~{}", s.changes));
    }
    if s.ahead > 0 {
        parts.push(format!("↑{}", s.ahead));
    }
    if s.behind > 0 {
        parts.push(format!("↓{}", s.behind));
    }
    parts.join(" ")
}

impl Shell {
    pub fn scope_row(&mut self, cx: &mut Context<Self>) -> Option<Div> {
        let ws = self.workspace.as_ref()?;
        let repo = self.repo.clone()?;
        let found = ws.find(&repo)?;
        let status = ws.status.get(&found.path).cloned().unwrap_or_default();
        let (_, stats) = status_stats(&status);
        let p = palette();
        let back = quiet_button("scope-back", "‹", true)
            .flex_none()
            .hoverable_tooltip(tip("Back to the repositories (Alt+Up)"))
            .on_click(
                cx.listener(|shell, _: &ClickEvent, window, cx| shell.back_to_folder(window, cx)),
            );
        let switch =
            quiet_glyph_button("scope-switch", glyph::CARET_DOWN, "", !self.busy())
                .flex_none()
                .child(self.chrome.sibling_anchor.probe())
                .hoverable_tooltip(tip("Switch to another repository in this folder"))
                .on_click(cx.listener(|shell, _: &ClickEvent, window, cx| {
                    shell.open_sibling_menu(window, cx)
                }));
        let heading = self.repo_heading(&found.label, status.branch.clone(), stats);
        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(space::ITEM_X / 2.0))
                .h(px(BAR_HEIGHT))
                .px(px(space::ITEM_X / 2.0))
                .border_b_1()
                .border_color(p.line)
                .child(back)
                .child(heading)
                .child(switch),
        )
    }

    pub fn open_sibling_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu.is_some() || self.busy() {
            return;
        }
        let Some(ws) = self.workspace.as_ref() else {
            return;
        };
        let tab = self.changes.mode;
        let this = cx.entity().downgrade();
        let items: Vec<MenuItem> = ws
            .repos
            .iter()
            .filter(|r| r.opens())
            .map(|r| {
                let stats = ws.status.get(&r.path).map(compact).unwrap_or_default();
                let label = if stats.is_empty() {
                    r.label.clone()
                } else {
                    format!("{}   {stats}", r.label)
                };
                let path = r.path.clone();
                let active = self.repo.as_ref().is_some_and(|a| recent::same(a, &r.path));
                let this = this.clone();
                MenuItem::action(label, true, move |window, cx| {
                    let path = path.clone();
                    let _ = this.update(cx, |shell, cx| {
                        shell.enter_repo(path, Some(tab), None, window, cx)
                    });
                })
                .checked(active)
            })
            .collect();
        let Some(anchor) = self.chrome.sibling_anchor.get() else {
            return;
        };
        let menu = cx.new(|cx| ContextMenu::anchored_to(anchor, items, window, cx));
        let subscription = cx.subscribe(&menu, |shell, _, _: &DismissEvent, cx| {
            shell.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, subscription));
        cx.notify();
    }
}
