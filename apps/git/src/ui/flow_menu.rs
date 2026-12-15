use gpui::{Context, DismissEvent, Pixels, Point, Window, prelude::*};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};

use super::branches::Leaf;
use super::shell::Shell;

impl Shell {
    pub fn open_branch_actions(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let this = cx.entity().downgrade();
        let flow_this = this.clone();
        let picker = this.clone();
        let items = vec![
            MenuItem::action("Branch flow...", true, move |window, cx| {
                let _ = flow_this.update(cx, |s, cx| s.open_flow(window, cx));
            }),
            MenuItem::action("Clean up branches...", !self.busy(), move |window, cx| {
                let _ = this.update(cx, |s, cx| s.open_cleanup(window, cx));
            }),
            MenuItem::action("Check out a branch…", !self.busy(), move |window, cx| {
                let _ = picker.update(cx, |s, cx| s.open_picker(window, cx));
            }),
        ];
        let anchor = self.chrome.branch_actions_anchor.get();
        let menu = cx.new(|cx| match anchor {
            Some(button) => ContextMenu::anchored_to(button, items, window, cx),
            None => ContextMenu::new(at, items, window, cx),
        });
        let subscription = cx.subscribe(&menu, |shell, _, _: &DismissEvent, cx| {
            shell.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, subscription));
        cx.notify();
    }

    pub fn branch_actions_probe(&self) -> impl IntoElement + use<> {
        self.chrome.branch_actions_anchor.probe()
    }

    pub fn flow_menu_items(&self, leaf: &Leaf, cx: &mut Context<Self>) -> Vec<MenuItem> {
        let Some(flow) = self.flow.flow() else {
            return Vec::new();
        };
        if !leaf.rev.starts_with("refs/heads/") {
            return Vec::new();
        }
        let name = leaf.name.clone();
        let locals = &self.flow.locals;
        let idle = !self.busy();
        let this = cx.entity().downgrade();
        let mut items = Vec::new();
        if !flow.targets(&name, locals, true).is_empty() {
            let this = this.clone();
            let start = name.clone();
            items.push(MenuItem::action(
                format!("Propagate from {name}..."),
                idle,
                move |window, cx| {
                    let _ = this.update(cx, |s, cx| s.open_propagate(start.clone(), window, cx));
                },
            ));
        }
        for to in flow.targets(&name, locals, false) {
            let this = this.clone();
            let from = name.clone();
            items.push(MenuItem::action(
                format!("Merge {name} into {to}..."),
                idle,
                move |window, cx| {
                    let _ = this.update(cx, |s, cx| {
                        s.open_manual_merge(from.clone(), to.clone(), window, cx)
                    });
                },
            ));
        }
        if !items.is_empty() {
            items.insert(0, MenuItem::separator());
        }
        items
    }

    pub fn flow_badge(&self, leaf: &Leaf) -> Option<(String, Option<String>)> {
        let flow = self.flow.flow()?;
        if !leaf.rev.starts_with("refs/heads/") || !flow.contains(&leaf.name) {
            return None;
        }
        let into = flow.targets(&leaf.name, &self.flow.locals, true);
        let mut tip = if into.is_empty() {
            "In the branch flow; it does not propagate further.".to_string()
        } else {
            format!("In the branch flow; propagates into {}.", into.join(", "))
        };
        let hint = self.flow.behind_of(&leaf.name).map(|(from, n)| {
            tip.push_str(&format!(
                "\n{from} has {n} commits that {} lacks. Propagate from {from} to bring them in.",
                leaf.name
            ));
            format!("{n} behind {from}")
        });
        Some((tip, hint))
    }
}
