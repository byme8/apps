use gpui::{
    ClipboardItem, Context, DismissEvent, Div, Pixels, Point, Stateful, Window, prelude::*,
};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};

use super::changes::LeftMode;
use super::keys::{CloseTab, NextTab, NextUsedTab, PreviousTab, PreviousUsedTab};
use super::shell::Shell;
use super::tabs::TabKey;

type Run = Box<dyn Fn(&mut Shell, &mut Window, &mut Context<Shell>)>;

impl Shell {
    pub fn open_tab_menu(
        &mut self,
        i: usize,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.changes.tabs.list.get(i) else {
            return;
        };
        let pinned = tab.pinned;
        let relative = tab.key.path().to_string();
        let absolute = self.repo.as_ref().map(|repo| {
            relative
                .split('/')
                .fold(repo.clone(), |acc, part| acc.join(part))
                .display()
                .to_string()
        });
        let copy = |text: String| -> Run {
            Box::new(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(text.clone())))
        };
        let tabs = &self.changes.tabs;
        let (others, right, all) = (tabs.others(i), tabs.right_of(i), tabs.all());
        let this = cx.entity().downgrade();
        let item = |label: &str, enabled: bool, run: Run| {
            let this = this.clone();
            MenuItem::action(label.to_string(), enabled, move |window, cx| {
                let _ = this.update(cx, |shell, cx| run(shell, window, cx));
            })
        };
        let bulk = |keys: Vec<TabKey>| -> Run {
            Box::new(move |s, w, cx| s.close_tabs(keys.clone(), w, cx))
        };
        let key = tab.key.clone();
        let pin: Run = Box::new(move |s, _, cx| {
            if let Some(i) = s.changes.tabs.find(&key) {
                s.pin_tab(i, !pinned, cx)
            }
        });
        let close = bulk(vec![tab.key.clone()]);
        let items = vec![
            item(if pinned { "Unpin" } else { "Pin" }, true, pin),
            MenuItem::separator(),
            item("Close", true, close),
            item("Close Others", !others.is_empty(), bulk(others)),
            item("Close to the Right", !right.is_empty(), bulk(right)),
            item("Close All", !all.is_empty(), bulk(all)),
            MenuItem::separator(),
            item(
                "Copy Path",
                absolute.is_some(),
                copy(absolute.unwrap_or_default()),
            ),
            item("Copy Relative Path", true, copy(relative)),
        ];
        let menu = cx.new(|cx| ContextMenu::new(at, items, window, cx));
        let subscription = cx.subscribe(&menu, |shell, _, _: &DismissEvent, cx| {
            shell.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, subscription));
        cx.notify();
    }

    pub fn reorder_tab(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        if self.changes.tabs.move_tab(from, to) {
            self.persist_tabs(cx);
            cx.notify();
        }
    }

    fn tab_keys_live(&self) -> bool {
        self.chords_live()
            && self.repo.is_some()
            && matches!(self.changes.mode, LeftMode::Changes | LeftMode::Files)
            && !self.changes.tabs.list.is_empty()
    }

    fn step_tab(&mut self, used: bool, forward: bool, cx: &mut Context<Self>) {
        let tabs = &self.changes.tabs;
        let len = tabs.list.len();
        let Some(active) = tabs.active.filter(|_| len > 1) else {
            return;
        };
        let next = match (used, forward) {
            (true, true) => tabs.by_use().get(1).copied(),
            (true, false) => tabs.by_use().last().copied(),
            (false, true) => Some((active + 1) % len),
            (false, false) => Some((active + len - 1) % len),
        };
        if let Some(i) = next {
            self.activate_tab(i, cx);
        }
    }

    pub fn tab_actions(&self, root: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        macro_rules! tab_key {
            ($action:ty, $run:expr) => {
                cx.listener(move |s: &mut Shell, _: &$action, w: &mut Window, cx| {
                    if s.tab_keys_live() {
                        $run(s, w, cx)
                    } else {
                        cx.propagate()
                    }
                })
            };
        }
        root.on_action(tab_key!(CloseTab, |s: &mut Shell, w, cx| {
            if let Some(i) = s.changes.tabs.active {
                s.close_tab_at(i, w, cx)
            }
        }))
        .on_action(tab_key!(NextUsedTab, |s: &mut Shell, _, cx| s
            .step_tab(true, true, cx)))
        .on_action(tab_key!(PreviousUsedTab, |s: &mut Shell, _, cx| s
            .step_tab(true, false, cx)))
        .on_action(tab_key!(NextTab, |s: &mut Shell, _, cx| s.step_tab(false, true, cx)))
        .on_action(tab_key!(PreviousTab, |s: &mut Shell, _, cx| s
            .step_tab(false, false, cx)))
    }
}
